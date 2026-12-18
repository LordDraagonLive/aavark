use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions, PgSslMode},
};
use std::{env, io::Write, time::Duration};
mod worker;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
enum Operation {
    Open {},
    Task {
        galaxy: String,
        thread: String,
        revision: i64,
        task: String,
        action: String,
        argument: String,
        digest: Option<String>,
        after: i64,
    },
    Switch {
        galaxy: String,
        revision: i64,
    },
    Page {
        galaxy: String,
        thread: String,
        revision: i64,
        after: i64,
    },
    Send {
        galaxy: String,
        thread: String,
        revision: i64,
        retry: String,
        body: String,
    },
}

async fn handle(
    State(pool): State<PgPool>,
    headers: HeaderMap,
    Json(request): Json<Operation>,
) -> Result<Response, StatusCode> {
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let (op, galaxy, thread, revision, cursor, retry, body) = match request {
        Operation::Task {
            galaxy,
            thread,
            revision,
            task,
            action,
            argument,
            digest,
            after,
        } => {
            if !matches!(
                action.as_str(),
                "plan" | "approve" | "dispatch" | "cancel" | "events"
            ) {
                return Err(StatusCode::FORBIDDEN);
            }
            let job = worker::Job {
                pool,
                token: token.to_owned(),
                galaxy,
                thread,
                revision,
                task,
                argument,
            };
            let (result, launch, _) = job.step(&action, digest.as_deref(), after).await?;
            if launch {
                tokio::spawn(job.run());
            }
            return response(result);
        }
        Operation::Open {} => ("open", None, None, 0, 0, None, None),
        Operation::Switch { galaxy, revision } => {
            ("switch", Some(galaxy), None, revision, 0, None, None)
        }
        Operation::Page {
            galaxy,
            thread,
            revision,
            after,
        } if after >= 0 => (
            "page",
            Some(galaxy),
            Some(thread),
            revision,
            after,
            None,
            None,
        ),
        Operation::Send {
            galaxy,
            thread,
            revision,
            retry,
            body,
        } if !body.trim().is_empty() && body.len() <= 2048 && !body.contains('\0') => (
            "send",
            Some(galaxy),
            Some(thread),
            revision,
            0,
            Some(retry),
            Some(body),
        ),
        _ => return Err(StatusCode::UNPROCESSABLE_ENTITY),
    };
    let result: String = sqlx::query_scalar("SELECT public.chat($1,$2,$3,$4,$5,$6,$7,$8)::text")
        .bind(token)
        .bind(op)
        .bind(galaxy)
        .bind(thread)
        .bind(revision)
        .bind(cursor)
        .bind(retry)
        .bind(body)
        .fetch_one(&pool)
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    response(result)
}

fn response(result: String) -> Result<Response, StatusCode> {
    match result.as_str() {
        "429" => Err(StatusCode::TOO_MANY_REQUESTS),
        "401" => Err(StatusCode::UNAUTHORIZED),
        "403" => Err(StatusCode::FORBIDDEN),
        "409" => Err(StatusCode::CONFLICT),
        "422" => Err(StatusCode::UNPROCESSABLE_ENTITY),
        _ => Ok((
            [
                (header::CONTENT_TYPE, "application/json"),
                (header::CACHE_CONTROL, "no-store"),
            ],
            result,
        )
            .into_response()),
    }
}

#[tokio::main(worker_threads = 2)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = PgConnectOptions::new()
        .host("127.0.0.1")
        .port(env::var("FIXTURE_PORT")?.parse()?)
        .username("chat_client")
        .password(&env::var("FIXTURE_PASSWORD")?)
        .database("postgres")
        .ssl_mode(PgSslMode::Disable);
    let pool = PgPoolOptions::new()
        .max_connections(4)
        .acquire_timeout(Duration::from_secs(4))
        .connect_with(config)
        .await?;
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await?;
    let app = Router::new()
        .route("/",get(|| async { ([(header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; script-src 'self'; connect-src 'self'; style-src 'self'; frame-ancestors 'none'")],
            Html(include_str!("../index.html"))) }))
        .route("/app.js",get(|| async { ([(header::CONTENT_TYPE,"text/javascript")],
            include_str!("../target/app.js")) }))
        .route("/app.css",get(|| async { ([(header::CONTENT_TYPE,"text/css")],
            include_str!("../app.css")) }))
        .route("/chat",post(handle)).layer(DefaultBodyLimit::max(8192)).with_state(pool);
    println!("{}", listener.local_addr()?.port());
    std::io::stdout().flush()?;
    axum::serve(listener, app).await?;
    Ok(())
}
