use super::*;
use serde_json::{Value, json};
use std::cell::Cell;

const SHOP: Connection = Connection {
    connector: STOCK,
    instance: "site-a",
    galaxy: "shop",
    company: "fixture",
};
const READ: Scope = Scope {
    principal: "reader",
    connection: SHOP,
    generation: 1,
};
struct Grants(Cell<Option<Scope>>);
impl Authority for Grants {
    fn permits(&self, s: Scope) -> bool {
        self.0.get() == Some(s)
    }
}

fn row(line: &str, qty: i64) -> Value {
    json!({"key":{"document":"receipt-1","line":line,"item":"sample","warehouse":"W","unit":"each"},"quantity":qty})
}
fn page(rows: Vec<Value>, next: Option<u32>) -> Value {
    json!({"company":"fixture","snapshot":"v1","next":next,"rows":rows})
}
struct Fixture<'a> {
    grant: &'a Grants,
    calls: Vec<(Table, u32)>,
    revoke_at: Option<usize>,
    offline_at: Option<usize>,
    pages: Vec<Vec<u8>>,
}
impl<'a> Fixture<'a> {
    fn new(grant: &'a Grants) -> Self {
        let a = page(vec![row("1", 7)], Some(1));
        let b = page(vec![row("1", 7), row("2", 4), row("3", 5)], None);
        let c = page(vec![row("1", 7), row("2", 9), row("4", 3)], None);
        Self {
            grant,
            calls: vec![],
            revoke_at: None,
            offline_at: None,
            pages: vec![a, b, c]
                .into_iter()
                .map(|p| p.to_string().into_bytes())
                .collect(),
        }
    }
}
impl Reader for Fixture<'_> {
    fn get(&mut self, c: Connection, t: Table, cursor: u32) -> Result<Vec<u8>, Failure> {
        assert_eq!(c, SHOP);
        self.calls.push((t, cursor));
        if self.revoke_at == Some(self.calls.len()) {
            self.grant.0.set(None)
        }
        if self.offline_at == Some(self.calls.len()) {
            return Err(Failure::Offline);
        }
        let n = match (t, cursor) {
            (Table::Document, 0) => 0,
            (Table::Document, 1) => 1,
            (Table::Ledger, 0) => 2,
            _ => return Err(Failure::Invalid),
        };
        Ok(self.pages[n].clone())
    }
}

#[test]
fn overlap_and_two_sided_discrepancies() {
    let auth = Grants(Cell::new(Some(READ)));
    let mut f = Fixture::new(&auth);
    let mut probe = Probe::new(SHOP);
    probe.refresh(&auth, READ, &mut f).unwrap();
    let r = probe.report(&auth, READ).unwrap().unwrap();
    assert_eq!((r.matches, r.duplicates, r.stale), (1, 1, false));
    assert_eq!(
        r.differences
            .iter()
            .map(|d| (d.key.line.as_str(), d.document, d.ledger))
            .collect::<Vec<_>>(),
        [
            ("2", Some(4), Some(9)),
            ("3", Some(5), None),
            ("4", None, Some(3))
        ]
    );
    assert_eq!(
        f.calls,
        [
            (Table::Document, 0),
            (Table::Document, 1),
            (Table::Ledger, 0)
        ]
    );
}

#[test]
fn wrong_unit_or_warehouse_is_not_converted() {
    let auth = Grants(Cell::new(Some(READ)));
    for (field, value) in [("unit", "box"), ("warehouse", "W2")] {
        let mut f = Fixture::new(&auth);
        let mut entry = row("1", 7);
        entry["key"][field] = json!(value);
        f.pages[2] = page(vec![entry], None).to_string().into_bytes();
        let r = reconcile(&auth, READ, &mut f).unwrap();
        assert_eq!(r.matches, 0);
        assert_eq!(r.differences.len(), 4);
    }
}

#[test]
fn disconnect_retains_only_complete_snapshot_and_recovers() {
    let auth = Grants(Cell::new(Some(READ)));
    let mut p = Probe::new(SHOP);
    let mut f = Fixture::new(&auth);
    f.offline_at = Some(2);
    assert_eq!(p.refresh(&auth, READ, &mut f), Err(Failure::Offline));
    assert!(p.report(&auth, READ).unwrap().is_none());
    p.refresh(&auth, READ, &mut f).unwrap();
    let mut f = Fixture::new(&auth);
    f.pages[0] = page(vec![row("5", 123)], Some(1)).to_string().into_bytes();
    f.offline_at = Some(3);
    assert_eq!(p.refresh(&auth, READ, &mut f), Err(Failure::Offline));
    let r = p.report(&auth, READ).unwrap().unwrap();
    assert!(r.stale);
    assert_eq!(r.differences.len(), 3);
    assert!(Probe::new(SHOP).report(&auth, READ).unwrap().is_none());
    p.refresh(&auth, READ, &mut Fixture::new(&auth)).unwrap();
    assert!(!p.report(&auth, READ).unwrap().unwrap().stale);
}

#[test]
fn reject_ungranted_grant_substitution_and_foreign_connections() {
    let auth = Grants(Cell::new(None));
    let mut p = Probe::new(SHOP);
    let mut f = Fixture::new(&auth);
    assert_eq!(p.refresh(&auth, READ, &mut f), Err(Failure::Denied));
    auth.0.set(Some(READ));
    assert_eq!(
        p.refresh(
            &auth,
            Scope {
                principal: "other",
                ..READ
            },
            &mut f
        ),
        Err(Failure::Denied)
    );
    for connection in [
        Connection {
            galaxy: "personal",
            ..SHOP
        },
        Connection {
            company: "other",
            ..SHOP
        },
        Connection {
            instance: "site-b",
            ..SHOP
        },
        Connection {
            connector: Connector {
                version: 2,
                ..STOCK
            },
            ..SHOP
        },
    ] {
        let foreign = Scope { connection, ..READ };
        auth.0.set(Some(foreign));
        assert_eq!(p.refresh(&auth, foreign, &mut f), Err(Failure::Denied));
        assert_eq!(p.report(&auth, foreign), Err(Failure::Denied));
    }
    assert!(f.calls.is_empty());
}

#[test]
fn revoke_during_fetch_blocks_publication_and_regrant_cannot_replay() {
    for n in [1, 2, 3] {
        let auth = Grants(Cell::new(Some(READ)));
        let mut p = Probe::new(SHOP);
        p.refresh(&auth, READ, &mut Fixture::new(&auth)).unwrap();
        let mut f = Fixture::new(&auth);
        f.revoke_at = Some(n);
        assert_eq!(p.refresh(&auth, READ, &mut f), Err(Failure::Denied));
        assert_eq!(f.calls.len(), n);
        assert_eq!(p.report(&auth, READ), Err(Failure::Denied));
        let fresh = Scope {
            generation: 2,
            ..READ
        };
        auth.0.set(Some(fresh));
        assert!(p.report(&auth, fresh).unwrap().is_none());
        assert_eq!(p.report(&auth, READ), Err(Failure::Denied));
    }
}

#[test]
fn reject_mixed_snapshots_repeated_cursors_conflicting_duplicates_and_bad_pages() {
    let auth = Grants(Cell::new(Some(READ)));
    let mut foreign = page(vec![], None);
    foreign["company"] = json!("other");
    let mut mixed = page(vec![], None);
    mixed["snapshot"] = json!("v2");
    for (index, payload, expected) in [
        (0, foreign, Failure::Invalid),
        (2, mixed, Failure::Conflict),
        (0, page(vec![], Some(0)), Failure::Invalid),
        (1, page(vec![row("1", 42)], None), Failure::Conflict),
        (0, page(vec![row("1", 1); 129], None), Failure::Limit),
        (
            0,
            page(vec![row("untrusted instruction", 2)], None),
            Failure::Invalid,
        ),
        (0, json!("x".repeat(BYTES)), Failure::Limit),
    ] {
        let mut f = Fixture::new(&auth);
        f.pages[index] = payload.to_string().into_bytes();
        assert_eq!(reconcile(&auth, READ, &mut f), Err(expected));
    }
}

#[test]
fn omitted_cursor_is_not_a_terminal_page() {
    let auth = Grants(Cell::new(Some(READ)));
    let mut f = Fixture::new(&auth);
    let mut partial = page(vec![row("1", 7)], None);
    partial.as_object_mut().unwrap().remove("next");
    f.pages[0] = partial.to_string().into_bytes();
    assert_eq!(reconcile(&auth, READ, &mut f), Err(Failure::Invalid));
    assert_eq!(f.calls.len(), 1);
}
