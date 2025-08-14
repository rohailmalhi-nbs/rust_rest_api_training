//! Main application entry point

use axum::{
    Router,
    routing::{get, post, put, delete},
};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;
use uuid::Uuid;

use models::Db;

mod config;
mod models;
mod services;
mod handlers;

use crate::config::Config;


// use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

/// Application entry point
#[tokio::main]
async fn main() {
    let db :Db= Arc::new(RwLock::new(HashMap::<Uuid, models::product::Product>::new()));

    let app: Router<_> = Router::new()
        //List all products
        .route("/products", get(handlers::product::list_all_products))
        // Create a product
        .route("/products", post(handlers::product::create_product))
        // Get product details
        .route("/product/{id}", get( handlers::product::get_product))
        // Update a product
        .route("/product/{id}", put(handlers::product::update_product))
        // Remove a product
        .route("/product/{id}", delete(handlers::product::remove_product))
        // Pass shared state
        .with_state(db);

    // Use Config to get the IP address and port
    let config = Config::from_env();
    let addr = config.socket_addr();

    println!("Listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
   