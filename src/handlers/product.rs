use actix_web::{delete, get, post, put, web, HttpResponse, Responder};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::models::product::{CreateProductRequest, Product, UpdateProductRequest};

// ---------------------------------------------------------------------------
// GET /products -- list all products
// ---------------------------------------------------------------------------

#[get("/products")]
pub async fn list_products(pool: web::Data<MySqlPool>) -> impl Responder {
    let result = sqlx::query_as::<_, Product>("SELECT * FROM products")
        .fetch_all(pool.get_ref())
        .await;

    match result {
        Ok(products) => HttpResponse::Ok().json(products),
        Err(e) => {
            eprintln!("Failed to fetch products: {e}");
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch products"
            }))
        }
    }
}

// ---------------------------------------------------------------------------
// GET /products/{id} -- get a single product by id
// ---------------------------------------------------------------------------

#[get("/products/{id}")]
pub async fn get_product(
    pool: web::Data<MySqlPool>,
    path: web::Path<String>,
) -> impl Responder {
    let id = path.into_inner();

    let result = sqlx::query_as::<_, Product>("SELECT * FROM products WHERE id = ?")
        .bind(&id)
        .fetch_optional(pool.get_ref())
        .await;

    match result {
        Ok(Some(product)) => HttpResponse::Ok().json(product),
        Ok(None) => HttpResponse::NotFound().json(serde_json::json!({
            "error": format!("Product with id '{}' not found", id)
        })),
        Err(e) => {
            eprintln!("Failed to fetch product {id}: {e}");
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch product"
            }))
        }
    }
}

// ---------------------------------------------------------------------------
// POST /products -- create a new product
// ---------------------------------------------------------------------------

#[post("/products")]
pub async fn create_product(
    pool: web::Data<MySqlPool>,
    body: web::Json<CreateProductRequest>,
) -> impl Responder {
    // --- Input validation ---------------------------------------------------
    if body.name.trim().is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Product name must not be empty"
        }));
    }
    if body.price < 0.0 {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Product price must be >= 0"
        }));
    }
    if body.stock < 0 {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Product stock must be >= 0"
        }));
    }

    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().naive_utc();

    let result = sqlx::query(
        "INSERT INTO products (id, name, description, price, stock, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(body.name.trim())
    .bind(&body.description)
    .bind(body.price)
    .bind(body.stock)
    .bind(now)
    .bind(now)
    .execute(pool.get_ref())
    .await;

    match result {
        Ok(_) => {
            let product = Product {
                id,
                name: body.name.trim().to_string(),
                description: body.description.clone(),
                price: body.price,
                stock: body.stock,
                created_at: now,
                updated_at: now,
            };
            HttpResponse::Created().json(product)
        }
        Err(e) => {
            eprintln!("Failed to create product: {e}");
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to create product"
            }))
        }
    }
}

// ---------------------------------------------------------------------------
// PUT /products/{id} -- update an existing product
// ---------------------------------------------------------------------------

#[put("/products/{id}")]
pub async fn update_product(
    pool: web::Data<MySqlPool>,
    path: web::Path<String>,
    body: web::Json<UpdateProductRequest>,
) -> impl Responder {
    let id = path.into_inner();

    // --- Validate optional fields if present --------------------------------
    if let Some(ref name) = body.name {
        if name.trim().is_empty() {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Product name must not be empty"
            }));
        }
    }
    if let Some(price) = body.price {
        if price < 0.0 {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Product price must be >= 0"
            }));
        }
    }
    if let Some(stock) = body.stock {
        if stock < 0 {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Product stock must be >= 0"
            }));
        }
    }

    // Check if product exists
    let existing = sqlx::query_as::<_, Product>("SELECT * FROM products WHERE id = ?")
        .bind(&id)
        .fetch_optional(pool.get_ref())
        .await;

    let existing = match existing {
        Ok(Some(p)) => p,
        Ok(None) => {
            return HttpResponse::NotFound().json(serde_json::json!({
                "error": format!("Product with id '{}' not found", id)
            }));
        }
        Err(e) => {
            eprintln!("Failed to fetch product {id}: {e}");
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch product"
            }));
        }
    };

    let name = body
        .name
        .as_ref()
        .map(|n| n.trim().to_string())
        .unwrap_or(existing.name);
    let description = body.description.clone().unwrap_or(existing.description);
    let price = body.price.unwrap_or(existing.price);
    let stock = body.stock.unwrap_or(existing.stock);
    let now = chrono::Utc::now().naive_utc();

    let result = sqlx::query(
        "UPDATE products SET name = ?, description = ?, price = ?, stock = ?, updated_at = ? \
         WHERE id = ?",
    )
    .bind(&name)
    .bind(&description)
    .bind(price)
    .bind(stock)
    .bind(now)
    .bind(&id)
    .execute(pool.get_ref())
    .await;

    match result {
        Ok(_) => {
            let product = Product {
                id,
                name,
                description,
                price,
                stock,
                created_at: existing.created_at,
                updated_at: now,
            };
            HttpResponse::Ok().json(product)
        }
        Err(e) => {
            eprintln!("Failed to update product: {e}");
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to update product"
            }))
        }
    }
}

// ---------------------------------------------------------------------------
// DELETE /products/{id} -- delete a product
// ---------------------------------------------------------------------------

#[delete("/products/{id}")]
pub async fn delete_product(
    pool: web::Data<MySqlPool>,
    path: web::Path<String>,
) -> impl Responder {
    let id = path.into_inner();

    // Check existence first so we can return 404 when appropriate
    let exists = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM products WHERE id = ?")
        .bind(&id)
        .fetch_one(pool.get_ref())
        .await;

    match exists {
        Ok(0) => {
            return HttpResponse::NotFound().json(serde_json::json!({
                "error": format!("Product with id '{}' not found", id)
            }));
        }
        Err(e) => {
            eprintln!("Failed to check product {id}: {e}");
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to delete product"
            }));
        }
        _ => {}
    }

    let result = sqlx::query("DELETE FROM products WHERE id = ?")
        .bind(&id)
        .execute(pool.get_ref())
        .await;

    match result {
        Ok(_) => HttpResponse::Ok().json(serde_json::json!({
            "message": format!("Product '{}' deleted", id)
        })),
        Err(e) => {
            eprintln!("Failed to delete product {id}: {e}");
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to delete product"
            }))
        }
    }
}

/// Register all product routes on the given `ServiceConfig`.
/// Call this from `configure_app` in lib.rs.
pub fn configure_product_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(list_products)
        .service(get_product)
        .service(create_product)
        .service(update_product)
        .service(delete_product);
}
