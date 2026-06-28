use axum::{
    routing::get,
    Router,
};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    // Endpoints
    let make_service: Router = Router::new().route("/", get(root));

    // Listen on port 3000
    let listener: TcpListener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, make_service).await.unwrap();
}

async fn root() -> &'static str {
    "Hello Axum!"
}
