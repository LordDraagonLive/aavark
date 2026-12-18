//! Synthetic gateway boundary. Session handles are supplied by the harness.
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions, PgSslMode},
};
use std::{env, time::Duration};

#[derive(Clone, Copy)]
struct Read<'a> {
    sid: &'a str,
    galaxy: &'a str,
    key: &'a str,
    action: &'a str,
    sku: &'a str,
    field: &'a str,
}

#[derive(Clone, Copy, PartialEq)]
enum Op {
    Submit,
    Cancel,
    Dispatch,
    Replay,
}

async fn apply(pool: &PgPool, r: Read<'_>, op: Op) -> Result<String, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let allowed: Option<bool> = sqlx::query_scalar("SELECT permitted($1,$2)")
        .bind(r.sid)
        .bind(r.galaxy)
        .fetch_one(&mut *tx)
        .await?;
    if allowed != Some(true) {
        return Ok("denied".into());
    }
    let digest: Vec<u8> = sqlx::query_scalar(
        "SELECT sha256(convert_to(jsonb_build_array($1::text,$2::text,$3::text)::text,'UTF8'))",
    )
    .bind(r.action)
    .bind(r.sku)
    .bind(r.field)
    .fetch_one(&mut *tx)
    .await?;
    if op == Op::Submit && r.action == "stock.read" && r.field == "units" {
        let inserted = sqlx::query(
            "INSERT INTO tasks(galaxy,sid,retry,fingerprint,state)
            VALUES ($1,$2,$3,$4,'queued') ON CONFLICT DO NOTHING",
        )
        .bind(r.galaxy)
        .bind(r.sid)
        .bind(r.key)
        .bind(&digest)
        .execute(&mut *tx)
        .await?;
        if inserted.rows_affected() == 1 {
            sqlx::query("INSERT INTO events VALUES ($1,$2,$3,1,'queued')")
                .bind(r.galaxy)
                .bind(r.sid)
                .bind(r.key)
                .execute(&mut *tx)
                .await?;
        }
    }
    let row: Option<(Vec<u8>, String, Option<i32>)> = sqlx::query_as(
        "SELECT fingerprint,state,units FROM tasks
         WHERE galaxy=$1 AND sid=$2 AND retry=$3 FOR UPDATE",
    )
    .bind(r.galaxy)
    .bind(r.sid)
    .bind(r.key)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((expected, mut state, mut units)) = row else {
        return Ok("denied".into());
    };
    if digest != expected {
        return Ok("conflict".into());
    }
    if op == Op::Replay {
        let history = sqlx::query_scalar(
            "SELECT string_agg(outcome,',' ORDER BY seq) FROM events
            WHERE galaxy=$1 AND sid=$2 AND retry=$3",
        )
        .bind(r.galaxy)
        .bind(r.sid)
        .bind(r.key)
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;
        return Ok(history);
    }
    if state == "queued" && matches!(op, Op::Cancel | Op::Dispatch) {
        if op == Op::Cancel {
            state = "cancelled".into();
        } else {
            // The shared session lock prevents revocation committing mid-read.
            units = sqlx::query_scalar("SELECT units FROM inventory WHERE galaxy=$1 AND sku=$2")
                .bind(r.galaxy)
                .bind(r.sku)
                .fetch_optional(&mut *tx)
                .await?;
            let proof: Option<i32> =
                sqlx::query_scalar("SELECT units FROM ledger WHERE galaxy=$1 AND sku=$2")
                    .bind(r.galaxy)
                    .bind(r.sku)
                    .fetch_optional(&mut *tx)
                    .await?;
            state = if units.is_some() && units == proof {
                "verified"
            } else {
                "unverified"
            }
            .into();
        }
        sqlx::query("UPDATE tasks SET state=$4,units=$5 WHERE galaxy=$1 AND sid=$2 AND retry=$3")
            .bind(r.galaxy)
            .bind(r.sid)
            .bind(r.key)
            .bind(&state)
            .bind(units)
            .execute(&mut *tx)
            .await?;
        sqlx::query("INSERT INTO events VALUES ($1,$2,$3,2,$4)")
            .bind(r.galaxy)
            .bind(r.sid)
            .bind(r.key)
            .bind(&state)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(match (state.as_str(), units) {
        ("verified", Some(n)) => format!("verified:{n}"),
        _ => state,
    })
}

#[tokio::main(worker_threads = 2)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use Op::*;
    let opts = PgConnectOptions::new()
        .host("127.0.0.1")
        .port(env::var("FIXTURE_PORT")?.parse()?)
        .username("fixture_client")
        .password(&env::var("FIXTURE_PASSWORD")?)
        .database("postgres")
        .ssl_mode(PgSslMode::Disable);
    let pool = PgPoolOptions::new()
        .max_connections(3)
        .acquire_timeout(Duration::from_secs(4))
        .connect_with(opts)
        .await?;
    let shop = Read {
        sid: "s1",
        galaxy: "shop",
        key: "same",
        action: "stock.read",
        sku: "demo-1",
        field: "units",
    };
    let personal = Read {
        sid: "s2",
        galaxy: "personal",
        ..shop
    };
    let revoke = Read {
        sid: "s3",
        key: "revoke",
        ..shop
    };
    let queued = Read {
        key: "waiting",
        ..shop
    };
    let call = |r, op| apply(&pool, r, op);
    match env::args().nth(1).as_deref() {
        Some("before") => {
            for r in [
                Read {
                    galaxy: "personal",
                    ..shop
                },
                Read {
                    sid: "unknown",
                    ..shop
                },
                Read {
                    action: "write",
                    ..shop
                },
            ] {
                assert_eq!(call(r, Submit).await?, "denied");
            }
            let (a, b) = tokio::try_join!(call(shop, Submit), call(shop, Submit))?;
            assert_eq!((a.as_str(), b.as_str()), ("queued", "queued"));
            for changed in [
                Read {
                    action: "write",
                    ..shop
                },
                Read {
                    sku: "changed",
                    ..shop
                },
                Read {
                    field: "changed",
                    ..shop
                },
            ] {
                assert_eq!(call(changed, Dispatch).await?, "conflict");
                assert_eq!(call(changed, Submit).await?, "conflict");
            }
            let (a, b) = tokio::try_join!(call(shop, Dispatch), call(shop, Dispatch))?;
            assert_eq!((a.as_str(), b.as_str()), ("verified:7", "verified:7"));
            for r in [personal, revoke, queued] {
                assert_eq!(call(r, Submit).await?, "queued");
            }
            assert_eq!(call(personal, Dispatch).await?, "verified:91");
            for sku in ["missing-proof", "bad-proof", "missing-item"] {
                let r = Read {
                    key: sku,
                    sku,
                    ..shop
                };
                assert_eq!(call(r, Submit).await?, "queued");
                assert_eq!(call(r, Dispatch).await?, "unverified");
            }
            let cancelled = Read {
                key: "cancel",
                ..shop
            };
            call(cancelled, Submit).await?;
            assert_eq!(call(cancelled, Cancel).await?, "cancelled");
            assert_eq!(call(cancelled, Dispatch).await?, "cancelled");
            let race = Read {
                key: "race",
                ..shop
            };
            call(race, Submit).await?;
            let (a, b) = tokio::try_join!(call(race, Cancel), call(race, Dispatch))?;
            assert_eq!(a, b);
            assert!(matches!(a.as_str(), "cancelled" | "verified:7"));
            println!(
                "PASS scoped receipts, conflicts, concurrent retries, negative proofs, cancellation race {a}"
            );
        }
        Some("after") => {
            for op in [Dispatch, Replay, Cancel] {
                assert_eq!(
                    call(
                        Read {
                            galaxy: "personal",
                            ..shop
                        },
                        op
                    )
                    .await?,
                    "denied"
                );
                assert_eq!(
                    call(
                        Read {
                            key: "revoke",
                            ..shop
                        },
                        op
                    )
                    .await?,
                    "denied"
                );
            }
            for op in [Submit, Dispatch, Replay, Cancel] {
                assert_eq!(call(revoke, op).await?, "denied");
                assert_eq!(call(personal, op).await?, "denied");
            }
            assert_eq!(call(shop, Submit).await?, "verified:7");
            assert_eq!(call(shop, Cancel).await?, "verified:7");
            assert_eq!(call(shop, Replay).await?, "queued,verified");
            assert_eq!(call(queued, Replay).await?, "queued");
            assert_eq!(call(queued, Dispatch).await?, "verified:7");
            println!("PASS restart, revocation, ordered replay, pending dispatch, terminal retry");
        }
        _ => return Err("select a fixture stage".into()),
    }
    pool.close().await;
    Ok(())
}
