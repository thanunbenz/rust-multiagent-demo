# Product Module Integration Notes

This file describes the steps needed to integrate the product module into the
application. The product model and handlers have been created but are not yet
wired into the main application.

## 1. Cargo.toml dependencies (if not already added)

```toml
sqlx = { version = "0.8", features = ["runtime-tokio", "mysql", "chrono"] }
uuid = { version = "1", features = ["v4"] }
chrono = { version = "0.4", features = ["serde"] }
```

## 2. src/models/mod.rs

Add the following line:

```rust
pub mod product;
```

## 3. src/handlers/mod.rs

Add the following line:

```rust
pub mod product;
```

## 4. src/lib.rs -- register product routes

Import the product handler and call `configure_product_routes` inside
`configure_app`:

```rust
use crate::handlers::product::configure_product_routes;

pub fn configure_app(cfg: &mut web::ServiceConfig) {
    cfg.service(health);
    configure_product_routes(cfg);
}
```

## 5. src/db.rs -- CREATE TABLE statement

Add the following migration to the database initialisation logic:

```sql
CREATE TABLE IF NOT EXISTS products (
    id          VARCHAR(36)    PRIMARY KEY,
    name        VARCHAR(255)   NOT NULL,
    description TEXT           NOT NULL,
    price       DOUBLE         NOT NULL,
    stock       INT            NOT NULL,
    created_at  DATETIME       NOT NULL,
    updated_at  DATETIME       NOT NULL
);
```

## 6. src/main.rs -- pass MySqlPool to the app

Ensure the `MySqlPool` is created and registered as app data so handlers can
access it via `web::Data<MySqlPool>`:

```rust
let pool = sqlx::MySqlPool::connect(&database_url).await?;

HttpServer::new(move || {
    App::new()
        .app_data(web::Data::new(pool.clone()))
        .configure(configure_app)
})
```
