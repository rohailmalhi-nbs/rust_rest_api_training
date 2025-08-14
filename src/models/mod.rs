//! Data models
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;
use uuid::Uuid;
use product::Product;

pub mod product;

/// Database type alias
pub type Db = Arc<RwLock<HashMap<Uuid, Product>>>;
