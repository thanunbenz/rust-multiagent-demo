use actix_web::{web, App, HttpServer};
use test_api::configure_app;
use test_api::db;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();
    env_logger::init();

    println!("Initializing database connection...");

    let pool = db::init_pool()
        .await
        .expect("Failed to create database pool");

    db::create_users_table(&pool)
        .await
        .expect("Failed to run users table migration");

    db::create_products_table(&pool)
        .await
        .expect("Failed to run products table migration");

    println!("Database initialized successfully");
    println!("Starting server at http://127.0.0.1:8080");

    HttpServer::new(move || {
        let cors = actix_cors::Cors::permissive();

        App::new()
            .wrap(cors)
            .app_data(web::Data::new(pool.clone()))
            .configure(configure_app)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
