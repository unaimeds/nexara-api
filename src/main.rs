mod models;
mod security;
mod routes;
mod services;
mod utils;
mod config;

use std::{io::stderr, time::Duration};

use axum::{extract::Request, http::{header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE}, HeaderValue, Method}, response::Response, Router};
use config::CONFIG;
use dotenvy_macro::dotenv;
use sqlx::{postgres::PgPoolOptions, PgPool};
use tokio::{io, net::TcpListener, signal};
use tower_http::{cors::{AllowOrigin, CorsLayer}, trace::TraceLayer};
use tracing::{error_span, Level, Span};
use tracing_subscriber::{fmt::{self, time::ChronoLocal}, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

const CONFIG_PATH: &str = "config.toml";
const DATABASE_URL: &str = dotenv!("DATABASE_URL");

#[tokio::main]
async fn main() {
    // setup thingsssss ;p
    setup_telemetry(Level::TRACE);

    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(DATABASE_URL)
        .await;
    let db = match db {
        Ok(db) => {
            tracing::info!("Connection with database established!");
            db
        }
        Err(why) => {
            tracing::error!("Failed to connect to the Postgres database!");
            tracing::error!("{why:?}");
            return;
        }
    };

    // and try to start the machinery
    if let Err(why) = run_api(db).await {
        tracing::error!("Uh Oh! There was an issue when starting API!");
        tracing::error!("{why:?}");
    }
}

async fn run_api(db: PgPool) -> io::Result<()> {
    let allow_origin = HeaderValue::from_str(&CONFIG.cors.allow_origin).unwrap();
    let router = add_trace_layer(routes::router(db))
        .layer(
            CorsLayer::new()
                .allow_methods([Method::GET, Method::POST, Method::PUT, Method::PATCH, Method::DELETE])
                .allow_origin(AllowOrigin::exact(allow_origin))
                .allow_credentials(true)
                .allow_headers([ACCEPT, AUTHORIZATION, CONTENT_TYPE])
        );

    let listener = TcpListener::bind(&CONFIG.api.bind_address).await?;
    tracing::info!("Hiyaa ;3 You can reach the API at http://{}", listener.local_addr()?);
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

fn setup_telemetry(level: Level) {
    let fmt = fmt::layer()
        .with_writer(stderr)
        .compact()
        .with_target(false)
        .with_thread_ids(false)
        .with_thread_names(false)
        .with_file(false)
        .with_line_number(false)
        .with_timer(ChronoLocal::new("%a, %b %d, %H:%M:%S%.3f".to_string()));

    let filter = EnvFilter::from_default_env()
            .add_directive(level.into());

    tracing_subscriber::registry()
        .with(filter)
        .with(fmt)
        .init()
}

fn add_trace_layer(router: Router) -> Router {
    router.layer(
        TraceLayer::new_for_http()
            .make_span_with(|req: &Request<_>| {
                error_span!("request",
                    uri = %req.uri(),
                    method = %req.method(),
                    status = tracing::field::Empty,
                    latency = tracing::field::Empty,
                )
            })
            .on_request(|_req: &Request<_>, _span: &Span| {
                tracing::trace!("Got request")
            })
            .on_response(|res: &Response<_>, latency: Duration, span: &Span| {
                span.record("status", tracing::field::display(res.status()));
                span.record("latency", tracing::field::display(format!("{}μs", latency.as_micros())));
                tracing::trace!("Responded")
            })
    )
}
