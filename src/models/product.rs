//! Product data models

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Product entity
#[derive(Debug, serde::Deserialize, serde::Serialize, Clone)]
pub struct Product {
    pub id: Uuid,
    pub name: String,
    pub price: f64
}

/// Product creation request
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CreateProduct {
    pub name: String,
    pub price: f64
}

/// Product update request
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct UpdateProduct {
    pub name: Option<String>,
    pub price: Option<f64>
}