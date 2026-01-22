mod app;
mod config;
mod db;
mod domain;
mod error;
mod llm;
mod models;
mod repo;
mod routes;
mod services;

use std::net::SocketAddr;
use dotenvy::dotenv;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok();
    
    let file_appender = tracing_appender::rolling::daily("logs", "through-backend.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
    
    tracing_subscriber::registry()
        .with(EnvFilter::from_default_env())
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(std::io::stdout)
                .with_target(true)
                .with_thread_ids(false)
        )
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(non_blocking)
                .with_target(true)
                .with_ansi(false)
        )
        .init();
    
    tracing::info!(r#"
    ──────────────────────────────────────────────
     Through

     Lenses become narratives.
     Narratives become chapters.
     Chapters shape the day.
    ──────────────────────────────────────────────"#);

    let database_url = std::env::var("DATABASE_URL")?;
    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".into());
    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8080);

    let db = db::connect(&database_url).await?;
    let router = app::build_router(db.clone());

    let db_worker = db.clone();
    tokio::spawn(async move {
        tracing::info!("starting notification worker");
        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;
            
            match services::scheduling::process_due_notifications(&db_worker).await {
                Ok(count) => {
                    if count > 0 {
                        tracing::info!("processed {} due notifications", count);
                    }
                }
                Err(e) => {
                    tracing::error!("notification worker error: {}", e);
                }
            }
        }
    });

    let addr: SocketAddr = format!("{}:{}", host, port).parse()?;
    tracing::info!("listening on http://{}", addr);

    axum::serve(tokio::net::TcpListener::bind(addr).await?, router).await?;
    Ok(())
}
