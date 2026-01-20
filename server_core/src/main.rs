pub mod user_service {
    tonic::include_proto!("user_service");
}

use axum::{Router, extract::Query, http::StatusCode, response::IntoResponse, routing::get};
use serde::Deserialize;
use tokio::net::TcpListener;

use crate::user_service::user_service_client::UserServiceClient;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let app = Router::new()
        .route("/health", get(async || "OK"))
        .route("/users", get(create_user));

    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("Server running on port 3000");
    axum::serve(listener, app).await.unwrap();
}

#[derive(Deserialize)]
struct CreateUserPayload {
    name: String,
}

async fn create_user(Query(payload): Query<CreateUserPayload>) -> impl IntoResponse {
    let mut client = UserServiceClient::connect("http://0.0.0.0:50051")
        .await
        .unwrap();

    let response = client
        .create_user(user_service::CreateUserPayload { name: payload.name })
        .await
        .unwrap();

    (StatusCode::OK, response.into_inner().id.to_string())
}
