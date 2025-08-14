# Rust Web API - Product Management

A REST API built with Rust using Axum framework for managing products with CRUD operations.

## Features

- Create, Read, Update, Delete products
- In-memory storage using HashMap with RwLock
- JSON API responses
- Environment-based configuration
- Product seeder for testing

## Prerequisites

- Rust 1.70+
- Cargo

## Installation

```bash
git clone https://github.com/rohailmalhi-nbs/rust_rest_api_training/tree/feature/basic_rest_api
cd basic_rest_api
cargo build
```

## Configuration

Create a `.env` file or set environment variables:

```env
SERVER_HOST=127.0.0.1
SERVER_PORT=3000
```

## Running the Server

```bash
cargo run
```

Server will start at `http://127.0.0.1:3000`

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/products` | List all products |
| POST | `/products` | Create a product |
| GET | `/product/{id}` | Get product by ID |
| PUT | `/product/{id}` | Update product |
| DELETE | `/product/{id}` | Delete product |

### Request/Response Examples

**Create Product:**
```bash
curl -X POST http://127.0.0.1:3000/products \
  -H "Content-Type: application/json" \
  -d '{"name": "Laptop", "price": 999.99}'
```

**Get All Products:**
```bash
curl http://127.0.0.1:3000/products
```

## Product Seeder

Generate 100 random products for testing:

```bash
cargo run --bin product_seeder
```

The seeder creates realistic product names combining:
- Brands: Apple, Samsung, Sony, Dell, HP, etc.
- Adjectives: Smart, Wireless, Portable, Premium, etc.
- Products: Phone, Laptop, Mouse, Keyboard, etc.
- Models: X1, Pro, Max, Elite, etc.

Example generated products:
- "Apple Smart Phone Pro"
- "Samsung Wireless Laptop Max"
- "Sony Premium Camera Elite"

## Dependencies

- `axum` - Web framework
- `tokio` - Async runtime
- `serde` - Serialization
- `uuid` - Unique identifiers
- `dotenvy` - Environment variables
- `reqwest` - HTTP client (seeder)
- `rand` - Random generation (seeder)

## Project Structure

```
src/
├── main.rs           # Application entry point
├── config.rs         # Configuration management
├── models/           # Data models
│   ├── mod.rs
│   └── product.rs
├── services/         # Business logic
│   ├── mod.rs
│   └── product.rs
├── handlers/         # HTTP handlers
│   ├── mod.rs
│   └── product.rs
└── bin/
    └── product_seeder.rs  # Test data generator
```