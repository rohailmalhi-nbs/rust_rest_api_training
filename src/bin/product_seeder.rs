use reqwest::Client;
use serde_json::json;
use rand::prelude::*;
// use rand::seq::SliceRandom;
use rand::Rng;
use tokio;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    let mut rng = rand::rng();
    
    let brands: [&str; 10] = ["Apple", "Samsung", "Sony", "Dell", "HP", "Lenovo", "Microsoft", "Google", "Amazon", "LG"];
    let adjectives: [&str; 10] = ["Smart", "Wireless", "Portable", "Premium", "Ultra", "Pro", "Mini", "Max", "Digital", "Electric"];
    let nouns: [&str; 10] = ["Phone", "Laptop", "Mouse", "Keyboard", "Speaker", "Camera", "Watch", "Tablet", "Monitor", "Headphones"];
    let models: [&str; 10] = ["X1", "Pro", "Max", "Elite", "Prime", "Ultra", "Plus", "Air", "Edge", "Neo"];
    
    for i in 1..=100 {
        let brand = brands.choose(&mut rng).unwrap();
        let adj = adjectives.choose(&mut rng).unwrap();
        let noun = nouns.choose(&mut rng).unwrap();
        let model = models.choose(&mut rng).unwrap();
        let name = format!("{} {} {} {}", brand, adj, noun, model);
        
        let product = json!({
            "name": name,
            "price": rng.random_range(10.0..1000.0)
        });
        
        let response = client
            .post("http://127.0.0.1:3000/products")
            .json(&product)
            .send()
            .await?;
            
        println!("Product {}: {} - {}", i, name, response.status());
    }
    
    Ok(())
}
