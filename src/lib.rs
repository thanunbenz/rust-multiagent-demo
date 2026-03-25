use actix_web::{get, web, HttpResponse, Responder};
use serde::Serialize;

pub mod db;
pub mod handlers;
pub mod models;

#[derive(Serialize)]
struct HealthResponse {
    status: String,
}

#[get("/health")]
async fn health() -> impl Responder {
    HttpResponse::Ok().json(HealthResponse {
        status: "ok".to_string(),
    })
}

pub fn configure_app(cfg: &mut web::ServiceConfig) {
    cfg.service(health)
        .service(handlers::user::list_users)
        .service(handlers::user::get_user)
        .service(handlers::user::create_user)
        .service(handlers::user::update_user)
        .service(handlers::user::delete_user);
    handlers::product::configure_product_routes(cfg);
}
