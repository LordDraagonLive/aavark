//! Disposable owner setup checks. No user-facing enrolment path.
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use chacha20poly1305::{
    ChaCha20Poly1305, KeyInit, Nonce,
    aead::{Aead, AeadCore, OsRng, Payload},
};
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions, PgSslMode},
};
use std::{
    env,
    io::{self, Read},
    time::Duration,
};
use totp_rs::{Algorithm, TOTP};
use zeroize::Zeroizing;

// Test inputs only. A production SID must come from a trusted Windows token.
const OWNER: &str = "S-1-5-21-111-222-333-1001";
const OTHER: &str = "S-1-5-21-111-222-333-1002";
const CLOCK: u64 = 1800000000;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

struct Candidate {
    password: Zeroizing<[u8; 32]>,
    otp: TOTP,
}

fn fixture_otp(seed: Vec<u8>) -> TOTP {
    TOTP::new(Algorithm::SHA1, 6, 0, 30, seed).expect("fixture TOTP parameters")
}

async fn attempt(
    pool: &PgPool,
    sid: &str,
    candidate: &Candidate,
    code: &str,
    cipher: &ChaCha20Poly1305,
    interrupt: bool,
) -> Result<bool> {
    let designated: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT FROM designation WHERE installation='fixture' AND sid=$1)",
    )
    .bind(sid)
    .fetch_one(pool)
    .await?;
    if !designated || !candidate.otp.check(code, CLOCK) {
        return Ok(false);
    }
    let salt = SaltString::generate(&mut OsRng);
    let verifier = Argon2::default()
        .hash_password(candidate.password.as_ref(), &salt)
        .map_err(|_| "verifier failure")?
        .to_string();
    let nonce = ChaCha20Poly1305::generate_nonce(&mut OsRng);
    let aad = format!("fixture/{sid}");
    let sealed = cipher
        .encrypt(
            &nonce,
            Payload {
                msg: &candidate.otp.secret,
                aad: aad.as_bytes(),
            },
        )
        .map_err(|_| "sealing failed")?;
    let mut tx = pool.begin().await?;
    let written = sqlx::query(
        "INSERT INTO owner_record
        SELECT installation,sid,$2,$3,$4 FROM designation
        WHERE installation='fixture' AND sid=$1 ON CONFLICT (installation) DO NOTHING",
    )
    .bind(sid)
    .bind(verifier)
    .bind(nonce.as_slice())
    .bind(sealed)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if interrupt && written == 1 {
        std::process::exit(42);
    }
    tx.commit().await?;
    Ok(written == 1)
}

#[tokio::main(worker_threads = 2)]
async fn main() -> Result<()> {
    let mut input = Zeroizing::new([0u8; 208]);
    io::stdin().read_exact(input.as_mut())?;
    let options = PgConnectOptions::new()
        .host("127.0.0.1")
        .port(env::var("FIXTURE_PORT")?.parse()?)
        .database("postgres")
        .username("enrol_fixture")
        .password(std::str::from_utf8(&input[..48])?)
        .ssl_mode(PgSslMode::Disable);
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(options)
        .await?;
    let cipher = ChaCha20Poly1305::new_from_slice(&input[48..80]).map_err(|_| "fixture key")?;
    let a = Candidate {
        password: Zeroizing::new(input[80..112].try_into()?),
        otp: fixture_otp(input[112..144].to_vec()),
    };
    let code = Zeroizing::new(a.otp.generate(CLOCK));
    match env::args().nth(1).as_deref() {
        Some("reject") => {
            let wrong = if *code == "000000" {
                "000001"
            } else {
                "000000"
            };
            assert!(!attempt(&pool, OTHER, &a, &code, &cipher, false).await?);
            assert!(!attempt(&pool, OWNER, &a, wrong, &cipher, false).await?);
            println!("PASS foreign synthetic SID and wrong TOTP denied");
        }
        Some("interrupt") => {
            attempt(&pool, OWNER, &a, &code, &cipher, true).await?;
            return Err("did not exercise uncommitted exit".into());
        }
        Some("race") => {
            let (first, second) = tokio::try_join!(
                attempt(&pool, OWNER, &a, &code, &cipher, false),
                attempt(&pool, OWNER, &a, &code, &cipher, false)
            )?;
            assert_ne!(first, second);
            println!("PASS competing setup requests committed exactly once");
        }
        Some("closed") => {
            let replacement = Candidate {
                password: Zeroizing::new(input[144..176].try_into()?),
                otp: fixture_otp(input[176..].to_vec()),
            };
            assert!(
                !attempt(
                    &pool,
                    OWNER,
                    &replacement,
                    &replacement.otp.generate(CLOCK),
                    &cipher,
                    false
                )
                .await?
            );
            let (hash, nonce, sealed): (String, Vec<u8>, Vec<u8>) = sqlx::query_as(
                "SELECT verifier,nonce,sealed_seed FROM owner_record
                 WHERE installation='fixture' AND sid=$1",
            )
            .bind(OWNER)
            .fetch_one(&pool)
            .await?;
            let verifier = PasswordHash::new(&hash).map_err(|_| "invalid verifier")?;
            assert!(
                Argon2::default()
                    .verify_password(a.password.as_ref(), &verifier)
                    .is_ok()
            );
            assert!(
                Argon2::default()
                    .verify_password(replacement.password.as_ref(), &verifier)
                    .is_err()
            );
            let aad = format!("fixture/{OWNER}");
            let nonce = Nonce::from_slice(&nonce);
            let open = |data: &[u8]| {
                cipher.decrypt(
                    nonce,
                    Payload {
                        msg: data,
                        aad: aad.as_bytes(),
                    },
                )
            };
            let otp = fixture_otp(open(&sealed).map_err(|_| "open failed")?);
            assert!(otp.check(&a.otp.generate(CLOCK + 30), CLOCK + 30));
            let mut damaged = sealed;
            damaged[0] ^= 1;
            assert!(open(&damaged).is_err());
            println!(
                "PASS replacement denied, original factors survived restart, tampering rejected"
            );
        }
        _ => return Err("unknown fixture stage".into()),
    }
    pool.close().await;
    Ok(())
}
