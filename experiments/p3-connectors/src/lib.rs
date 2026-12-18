//! Offline Phase 3 probe. No network transport or credential loader.
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Connector {
    pub name: &'static str,
    pub version: u16,
}
pub const STOCK: Connector = Connector {
    name: "erpnext.stock.fixture",
    version: 1,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Connection {
    pub connector: Connector,
    pub instance: &'static str,
    pub galaxy: &'static str,
    pub company: &'static str,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Scope {
    pub principal: &'static str,
    pub connection: Connection,
    pub generation: u64,
}

// Supplied by the trusted harness. No grant fields come from a page.
pub trait Authority {
    fn permits(&self, scope: Scope) -> bool;
}
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Table {
    Document,
    Ledger,
}
pub trait Reader {
    fn get(
        &mut self,
        connection: Connection,
        table: Table,
        cursor: u32,
    ) -> Result<Vec<u8>, Failure>;
}
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Failure {
    Denied,
    Offline,
    Invalid,
    Limit,
    Conflict,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub document: String,
    pub line: String,
    pub item: String,
    pub warehouse: String,
    pub unit: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    key: Line,
    quantity: i64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Page {
    company: String,
    snapshot: String,
    // Explicit null ends a stream. A missing cursor field is an invalid page.
    #[serde(deserialize_with = "cursor")]
    next: Option<u32>,
    rows: Vec<Row>,
}
fn cursor<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<u32>, D::Error> {
    Option::<u32>::deserialize(d)
}

#[derive(Debug, Eq, PartialEq)]
pub struct Difference {
    pub key: Line,
    pub document: Option<i64>,
    pub ledger: Option<i64>,
}
#[derive(Debug, Eq, PartialEq)]
pub struct Report {
    pub snapshot: String,
    pub matches: usize,
    pub differences: Vec<Difference>,
    pub duplicates: usize,
    pub stale: bool,
}

fn check(auth: &impl Authority, scope: Scope) -> Result<(), Failure> {
    if scope.connection.connector == STOCK && auth.permits(scope) {
        Ok(())
    } else {
        Err(Failure::Denied)
    }
}
fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 80
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
}

// These bounds and the one-to-one source-line key are test parameters only.
const PAGES: usize = 32;
const BYTES: usize = 64 * 1024;
type Records = BTreeMap<Line, i64>;
fn collect(
    auth: &impl Authority,
    scope: Scope,
    reader: &mut impl Reader,
    table: Table,
    snapshot: &mut Option<String>,
    duplicates: &mut usize,
) -> Result<Records, Failure> {
    let mut cursor = 0;
    let mut seen = BTreeSet::new();
    let mut records = Records::new();
    for _ in 0..PAGES {
        if !seen.insert(cursor) {
            return Err(Failure::Invalid);
        }
        check(auth, scope)?;
        let response = reader.get(scope.connection, table, cursor);
        check(auth, scope)?;
        let raw = response?;
        if raw.len() > BYTES {
            return Err(Failure::Limit);
        }
        let page: Page = serde_json::from_slice(&raw).map_err(|_| Failure::Invalid)?;
        if page.company != scope.connection.company || !identifier(&page.snapshot) {
            return Err(Failure::Invalid);
        }
        if snapshot.get_or_insert_with(|| page.snapshot.clone()) != &page.snapshot {
            return Err(Failure::Conflict);
        }
        if page.rows.len() > 128 {
            return Err(Failure::Limit);
        }
        for Row { key, quantity } in page.rows {
            if ![
                &key.document,
                &key.line,
                &key.item,
                &key.warehouse,
                &key.unit,
            ]
            .into_iter()
            .all(|v| identifier(v))
            {
                return Err(Failure::Invalid);
            }
            if let Some(prev) = records.insert(key, quantity) {
                if prev != quantity {
                    return Err(Failure::Conflict);
                }
                *duplicates += 1;
            }
        }
        match page.next {
            Some(next) => cursor = next,
            None => return Ok(records),
        }
    }
    Err(Failure::Limit)
}

fn reconcile(
    auth: &impl Authority,
    scope: Scope,
    reader: &mut impl Reader,
) -> Result<Report, Failure> {
    let mut snapshot = None;
    let mut duplicates = 0;
    let docs = collect(
        auth,
        scope,
        reader,
        Table::Document,
        &mut snapshot,
        &mut duplicates,
    )?;
    let ledger = collect(
        auth,
        scope,
        reader,
        Table::Ledger,
        &mut snapshot,
        &mut duplicates,
    )?;
    let keys: BTreeSet<_> = docs.keys().chain(ledger.keys()).collect();
    let mut report = Report {
        snapshot: snapshot.ok_or(Failure::Invalid)?,
        matches: 0,
        differences: vec![],
        duplicates,
        stale: false,
    };
    for key in keys {
        let document = docs.get(key).copied();
        let ledger = ledger.get(key).copied();
        if document == ledger {
            report.matches += 1
        } else {
            report.differences.push(Difference {
                key: key.clone(),
                document,
                ledger,
            })
        }
    }
    Ok(report)
}

// One cache slot per connection. A new grant cannot revive the earlier snapshot.
pub struct Probe {
    binding: Connection,
    last: Option<(Scope, Report)>,
}
impl Probe {
    pub fn new(binding: Connection) -> Self {
        Self {
            binding,
            last: None,
        }
    }
    fn authorize(&self, auth: &impl Authority, scope: Scope) -> Result<(), Failure> {
        if self.binding != scope.connection {
            return Err(Failure::Denied);
        }
        check(auth, scope)
    }
    pub fn refresh(
        &mut self,
        auth: &impl Authority,
        scope: Scope,
        reader: &mut impl Reader,
    ) -> Result<(), Failure> {
        self.authorize(auth, scope)?;
        if let Some((_, report)) = &mut self.last {
            report.stale = true
        }
        let result = reconcile(auth, scope, reader);
        self.authorize(auth, scope)?;
        self.last = Some((scope, result?));
        Ok(())
    }
    pub fn report(&self, auth: &impl Authority, scope: Scope) -> Result<Option<&Report>, Failure> {
        self.authorize(auth, scope)?;
        Ok(self
            .last
            .as_ref()
            .filter(|(saved, _)| *saved == scope)
            .map(|(_, r)| r))
    }
}

pub mod dispatch;
pub mod source;
#[cfg(test)]
mod tests;
