//! Product HTTP handlers

use axum::{
    extract::{Path, State},
    Json,
    http::StatusCode,
    response::{Response, IntoResponse}
};
use uuid::Uuid;
use crate::{
    models::{
        product::{Product, CreateProduct, UpdateProduct},
        Db
    },
    services::product as product_service
};


/// List all products
pub async fn list_all_products(
    State(db): State<Db>
) -> Json<Vec<Product>> {
    let products = product_service::list_all_products(db).await;
    Json(products)
}

/// Create a new product
pub async fn create_product(
    State(db): State<Db>, 
    Json(new_product): Json<CreateProduct>
) -> Result<String, (StatusCode, String)> {
    match product_service::create_product(db, new_product).await {
        Ok(_) => Ok("Product has been added successfully".into()),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, format!("Error: {}", e)))
    }
}

/// Get product by ID
pub async fn get_product(
    State(db): State<Db>,
    Path(id): Path<Uuid>
) -> Response {
    match product_service::get_product(db, id).await {
        Some(product) => (StatusCode::OK, Json(product)).into_response(),
        None => (StatusCode::NOT_FOUND, "Product Not Found").into_response(),
        // Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, format!("Error: {}", e)))
    }
}

/// Update product
pub async fn update_product(
    State(db): State<Db>,
    Path(id): Path<Uuid>,
    Json(updated_product): Json<UpdateProduct>
) -> Response {
    match product_service::update_product(db, id, updated_product).await {
        Some(product) => (StatusCode::OK, Json(product)).into_response(),
        None => (StatusCode::NOT_FOUND, "Product Not Found").into_response(),
        // Err(_e) => Err(StatusCode::INTERNAL_SERVER_ERROR)
    }
}

/// Remove a product
pub async fn remove_product(
    State(db): State<Db>,
    Path(product_id): Path<Uuid>,
) -> Result<String, (StatusCode, String)> {
    let removed = product_service::remove_product(db, product_id).await;
    if removed{
        Ok("Product has been removed successfully.".into())
    }
    else{
        Err((StatusCode::BAD_REQUEST, "Product removal unsuccessful.".to_string()))
    }
    
}