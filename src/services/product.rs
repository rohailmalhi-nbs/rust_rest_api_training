//! Product business logic service

// use std::collections::hash_map::Entry;
use crate::models::{
    product::{
        CreateProduct, 
        Product, 
        UpdateProduct
    },
    Db
};
use uuid::Uuid;

/// Get all products
pub async fn list_all_products(db: Db) -> Vec<Product>{
    let products = db.read().await;
    products.values().cloned().collect()
}

/// Create new product
pub async fn create_product(db: Db, 
                            new_product: CreateProduct
                        ) -> Result<Product, String>
{
    let mut products = db.write().await;

    let product = Product{
        id: Uuid::new_v4(),
        name: new_product.name,
        price: new_product.price
    };

    products.insert(product.id, product.clone());
    Ok(product)
}

/// Get product by ID
pub async fn get_product(db: Db, product_id: Uuid) -> Option<Product>{
    let products = db.read().await;
    products.get(&product_id).cloned()
}

/// Update existing product
pub async fn update_product(db: Db, 
                            product_id: Uuid, 
                            updated_product: UpdateProduct
                        ) -> Option<Product>
{
    let mut products = db.write().await;
    // Entry API based implemenation
    // match products.entry(product_id) {
    //     Entry::Occupied(mut entry) => {
    //         let product = entry.get_mut();
    //         if let Some(name) = updated_product.name {
    //             product.name = name
    //         }
    //         if let Some(price) = updated_product.price {
    //             product.price = price;
    //         }
    //         Some(product.clone())
    //     }
    //     Entry::Vacant(_) => None,
    // }
    match products.get_mut(&product_id) {
        Some(product) => {
            if let Some(name) = updated_product.name {
                product.name = name
            }
            if let Some(price) = updated_product.price {
                product.price = price;
            }
            Some(product.clone())
        }
        None => None
    }
}

/// Remove product by ID
pub async fn remove_product(db: Db, product_id: Uuid) -> bool {
    let mut products = db.write().await;
    products.remove(&product_id).is_some()
}