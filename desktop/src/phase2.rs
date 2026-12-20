//! Disposable synthetic versions only. No product memory policy.
use super::*;
use chacha20poly1305::aead::{OsRng, rand_core::RngCore};
use sqlx::PgConnection;

#[derive(Clone, Copy, PartialEq)]
struct Scope<'a> {
    owner: &'a str,
    galaxy: &'a str,
}
#[derive(Clone, Copy)]
struct Citation<'a> {
    scope: Scope<'a>,
    kind: &'a str,
    key: &'a str,
    version: i32,
}

async fn append(db: &mut PgConnection, c: Citation<'_>, body: &str) -> Result<bool> {
    let inserted = sqlx::query(
        "INSERT INTO versions(owner,galaxy,kind,key,version,body)
        SELECT $1,$2,$3,$4,$5,$6 WHERE $5::int = 1 + (SELECT coalesce(max(version),0)
        FROM versions WHERE owner=$1 AND galaxy=$2 AND kind=$3 AND key=$4)
        ON CONFLICT DO NOTHING",
    )
    .bind(c.scope.owner)
    .bind(c.scope.galaxy)
    .bind(c.kind)
    .bind(c.key)
    .bind(c.version)
    .bind(body)
    .execute(db)
    .await?;
    Ok(inserted.rows_affected() == 1)
}
async fn open(db: &mut PgConnection, viewer: Scope<'_>, c: Citation<'_>) -> Result<Option<String>> {
    if c.scope != viewer {
        return Ok(None);
    }
    Ok(sqlx::query_scalar("SELECT body FROM versions WHERE owner=$1 AND galaxy=$2 AND kind=$3 AND key=$4 AND version=$5")
        .bind(viewer.owner).bind(viewer.galaxy).bind(c.kind).bind(c.key).bind(c.version)
        .fetch_optional(db).await?)
}
async fn lookup(
    db: &mut PgConnection,
    s: Scope<'_>,
    kind: &str,
    term: &str,
) -> Result<Vec<(String, i32)>> {
    // Only search current revisions. A superseded match must never resurface.
    Ok(sqlx::query_as(
        "WITH latest AS (
        SELECT DISTINCT ON (key) key,version,body FROM versions
        WHERE owner=$1 AND galaxy=$2 AND kind=$3 ORDER BY key,version DESC)
        SELECT key,version FROM latest WHERE strpos(lower(body),lower($4))>0 ORDER BY key LIMIT 10",
    )
    .bind(s.owner)
    .bind(s.galaxy)
    .bind(kind)
    .bind(term)
    .fetch_all(db)
    .await?)
}

fn total(source: &str, selection: &str) -> Option<u64> {
    let ids: Vec<_> = selection.split(',').map(str::trim).collect();
    let mut sum = 0u64;
    let mut found = Vec::new();
    for line in source.lines() {
        let columns: Vec<_> = line.split('|').collect();
        let [id, status, _, qty, price] = columns.as_slice() else {
            return None;
        };
        if *status == "VOID" {
            continue;
        }
        if *status != "BILLED" || found.contains(id) {
            return None;
        }
        found.push(*id);
        sum = sum.checked_add(qty.parse::<u64>().ok()?.checked_mul(price.parse().ok()?)?)?;
    }
    (!found.is_empty() && ids == found).then_some(sum)
}

#[tokio::test]
#[ignore = "use desktop/phase2.py with temporary PostgreSQL and native model"]
async fn demonstration() -> Result<()> {
    let root = std::path::PathBuf::from(std::env::var("AARVAK_ROOT")?);
    assert!(
        root.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("aarvak-phase2-")
    );
    assert!(root.read_dir()?.next().is_none());
    let mut keys = Zeroizing::new(vec![0u8; 96]);
    OsRng.fill_bytes(&mut keys);
    let store = storage::Database::connect("a".repeat(64), keys).await?;
    let mut db = store.pool.acquire().await?;
    sqlx::query(
        "CREATE TEMP TABLE versions(owner text,galaxy text,kind text,key text,version integer,
      body text NOT NULL,PRIMARY KEY(owner,galaxy,kind,key,version))",
    )
    .execute(&mut *db)
    .await?;
    let here = Scope {
        owner: &store.owner,
        galaxy: "personal",
    };
    let other = Scope {
        galaxy: "development",
        ..here
    };
    let first = Citation {
        scope: here,
        kind: "memory",
        key: "delivery",
        version: 1,
    };
    let second = Citation {
        version: 2,
        ..first
    };
    assert!(append(&mut db, first, "Delivery on Monday").await?);
    assert!(
        append(
            &mut db,
            Citation {
                scope: other,
                ..first
            },
            "Delivery on Monday"
        )
        .await?
    );
    assert!(append(&mut db, second, "Delivery on Friday | සිකුරාදා බෙදාහැරීම").await?);
    assert!(!append(&mut db, second, "stale decision").await?);
    assert!(lookup(&mut db, here, "memory", "Monday").await?.is_empty());
    assert_eq!(lookup(&mut db, other, "memory", "Monday").await?.len(), 1);
    for term in ["friday", "සිකුරාදා", "බෙදාහැරීම"] {
        let hits = lookup(&mut db, here, "memory", term).await?;
        assert_eq!(hits, vec![("delivery".to_owned(), 2)]);
        let citation = Citation {
            key: &hits[0].0,
            version: hits[0].1,
            ..first
        };
        assert!(
            open(&mut db, here, citation)
                .await?
                .unwrap()
                .contains("Friday")
        );
    }
    assert_eq!(
        open(&mut db, here, first).await?.as_deref(),
        Some("Delivery on Monday")
    );
    assert!(open(&mut db, other, second).await?.is_none());
    assert!(
        open(
            &mut db,
            Scope {
                owner: "other",
                ..here
            },
            second
        )
        .await?
        .is_none()
    );
    assert!(
        open(
            &mut db,
            here,
            Citation {
                version: 3,
                ..first
            }
        )
        .await?
        .is_none()
    );
    let doc = Citation {
        scope: here,
        kind: "document",
        key: "sample",
        version: 1,
    };
    assert!(
        append(
            &mut db,
            doc,
            "A|BILLED|Tea|3|1200\nB|VOID|Box|1|9999\nC|BILLED|Rice|2|350"
        )
        .await?
    );
    assert!(lookup(&mut db, here, "memory", "Tea").await?.is_empty());
    let source = open(&mut db, here, doc).await?.unwrap();
    let prompt = format!(
        "Extract only the IDs of BILLED rows from this synthetic document. Exclude VOID rows. Return just comma-separated IDs in source order. No words, greeting or punctuation besides commas.\n{source}"
    );
    let selected = timeout(
        Duration::from_secs(180),
        inference::reply(
            here.galaxy,
            "fixture",
            &prompt,
            vec![],
            &crate::models::Pin::default(),
        ),
    )
    .await??;
    assert_eq!(total(&source, &selected), Some(4300));
    for bad in ["A", "A,B,C", "A,A,C", "A,C,D", "4300"] {
        assert_eq!(total(&source, bad), None)
    }
    assert_eq!(total("X|BILLED|Tea|18446744073709551615|2", "X"), None);
    assert!(
        append(
            &mut db,
            Citation { version: 2, ..doc },
            "A|BILLED|Tea|1|1200"
        )
        .await?
    );
    assert_eq!(open(&mut db, here, doc).await?, Some(source));
    drop(db);
    store.pool.close().await;
    Ok(())
}
