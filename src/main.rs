use std::{net::SocketAddr, path::PathBuf, time::Instant};

use axum::{
    Router,
    extract::{ConnectInfo, Request},
    middleware::{self, Next},
    response::Response,
    serve::{Listener, ListenerExt},
};
use serde::{Deserialize, Serialize};
use tower_http::services::{ServeDir, ServeFile};
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[derive(Serialize, Deserialize)]
struct ServerConfig {
    addr: String,
    port: String,
    html_root: PathBuf,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            addr: "127.0.0.1".to_string(),
            port: "3000".to_string(),
            html_root: PathBuf::from("dist"),
        }
    }
}

async fn load_config(path: &str) -> ServerConfig {
    match tokio::fs::read_to_string(path).await {
        Ok(contents) => serde_json::from_str(&contents).expect("invalid server config"),
        Err(e) => {
            tracing::error!("Failed to open server config at {path}: {e}");
            tracing::info!("Using default server config");

            let config = ServerConfig::default();
            let json = serde_json::to_string_pretty(&config).expect("failed to serialize config");
            tokio::fs::write(path, json)
                .await
                .expect("failed to write default server_config.json");

            config
        }
    }
}

#[tokio::main]
async fn main() {
    let file_appender = tracing_appender::rolling::daily("logs", "server.log");
    let (file_writer, _guard) = tracing_appender::non_blocking(file_appender);

    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(fmt::layer()) // console
        .with(fmt::layer().with_writer(file_writer).with_ansi(false)) // file
        .init();

    let config = load_config("server_config.json").await;

    let not_found = ServeFile::new(config.html_root.join("404.html"));
    let static_files = ServeDir::new(&config.html_root).not_found_service(not_found);

    let app = Router::new()
        .fallback_service(static_files)
        .layer(middleware::from_fn(log_requests));

    let bind_addr = format!("{}:{}", &config.addr, &config.port);
    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .expect("failed to bind listener")
        .tap_io(|stream| match stream.peer_addr() {
            Ok(addr) => tracing::info!("new connection from {addr}"),
            Err(err) => tracing::warn!("new connection, unknown peer: {err}"),
        });

    tracing::info!(
        "listening on http://{}",
        listener
            .local_addr()
            .unwrap_or_else(|_| bind_addr.parse().unwrap())
    );

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
}

async fn log_requests(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
) -> Response {
    let method = req.method().clone();
    let uri = req.uri().clone();
    let start = Instant::now();

    tracing::info!("--> {method} {uri} from {addr}");

    let res = next.run(req).await;

    let status = res.status();
    let ms = start.elapsed().as_secs_f64() * 1000.0;

    if status.is_server_error() {
        tracing::error!("<-- {method} {uri} {status} {ms:.2}ms");
    } else if status.is_client_error() {
        tracing::warn!("<-- {method} {uri} {status} {ms:.2}ms");
    } else {
        tracing::info!("<-- {method} {uri} {status} {ms:.2}ms");
    }

    res
}
