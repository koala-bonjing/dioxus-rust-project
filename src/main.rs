mod routes;
mod models;
mod db;



use axum::{Router,routing::{ get, post}};
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main(){
    let app = Router::new()
    .route("/users", post(routes::users::create_user))
    .route("/users/{id}", get(routes::users::get_user))
    .layer(CorsLayer::permissive());

    
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("🚀 Server running on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}

