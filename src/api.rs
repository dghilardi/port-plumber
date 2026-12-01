use std::fs;
use std::future::{Future, IntoFuture};
use std::io;
use std::net::IpAddr;
use std::path::Path;
use anyhow::Context;
use axum::{Json, Router};
use axum::extract::{State};
use axum::routing::get;
use tokio::net::UnixListener;
use crate::resolver::NameResolver;

pub fn build_server(
    path: &Path,
    name_resolver: NameResolver,
) -> anyhow::Result<impl Future<Output = io::Result<()>>> {
    if path.exists() {
        fs::remove_file(path)
            .context("Could not remove old socket!")?;
    }

    let app = Router::new()
        .route("/list", get(list_endpoints))
        .route("/resolve/{name}", get(resolve_endpoint))
        .with_state(name_resolver);

    let listener = UnixListener::bind(path)?;
    Ok(axum::serve(listener, app).into_future())
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Endpoint {
    pub ip: IpAddr,
}

async fn list_endpoints() -> Json<Vec<Endpoint>> {
    Json(vec![])
}

async fn resolve_endpoint(
    axum::extract::Path(name): axum::extract::Path<String>,
    State(state): State<NameResolver>
) -> Json<Option<Endpoint>> {
    let res = state.resolve(&name)
        .map(|ip| Endpoint { ip });

    Json(res)
}
