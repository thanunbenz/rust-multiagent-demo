use actix_web::{delete, get, post, put, web, HttpResponse, Responder};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::models::user::{CreateUserRequest, UpdateUserRequest, User};

#[get("/users")]
async fn list_users(pool: web::Data<MySqlPool>) -> impl Responder {
    let result = sqlx::query_as::<_, User>("SELECT id, name, email, created_at, updated_at FROM users")
        .fetch_all(pool.get_ref())
        .await;

    match result {
        Ok(users) => HttpResponse::Ok().json(users),
        Err(e) => {
            eprintln!("Failed to fetch users: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch users"
            }))
        }
    }
}

#[get("/users/{id}")]
async fn get_user(pool: web::Data<MySqlPool>, path: web::Path<String>) -> impl Responder {
    let user_id = path.into_inner();

    let result = sqlx::query_as::<_, User>(
        "SELECT id, name, email, created_at, updated_at FROM users WHERE id = ?",
    )
    .bind(&user_id)
    .fetch_optional(pool.get_ref())
    .await;

    match result {
        Ok(Some(user)) => HttpResponse::Ok().json(user),
        Ok(None) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "User not found"
        })),
        Err(e) => {
            eprintln!("Failed to fetch user: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch user"
            }))
        }
    }
}

#[post("/users")]
async fn create_user(
    pool: web::Data<MySqlPool>,
    body: web::Json<CreateUserRequest>,
) -> impl Responder {
    let name = body.name.trim();
    let email = body.email.trim();

    if name.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Name must not be empty"
        }));
    }

    if email.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Email must not be empty"
        }));
    }

    let id = Uuid::new_v4().to_string();

    let result = sqlx::query(
        "INSERT INTO users (id, name, email) VALUES (?, ?, ?)",
    )
    .bind(&id)
    .bind(name)
    .bind(email)
    .execute(pool.get_ref())
    .await;

    match result {
        Ok(_) => {
            let user = sqlx::query_as::<_, User>(
                "SELECT id, name, email, created_at, updated_at FROM users WHERE id = ?",
            )
            .bind(&id)
            .fetch_one(pool.get_ref())
            .await;

            match user {
                Ok(user) => HttpResponse::Created().json(user),
                Err(e) => {
                    eprintln!("Failed to fetch created user: {}", e);
                    HttpResponse::InternalServerError().json(serde_json::json!({
                        "error": "User created but failed to fetch"
                    }))
                }
            }
        }
        Err(e) => {
            eprintln!("Failed to create user: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to create user"
            }))
        }
    }
}

#[put("/users/{id}")]
async fn update_user(
    pool: web::Data<MySqlPool>,
    path: web::Path<String>,
    body: web::Json<UpdateUserRequest>,
) -> impl Responder {
    let user_id = path.into_inner();

    let existing = sqlx::query_as::<_, User>(
        "SELECT id, name, email, created_at, updated_at FROM users WHERE id = ?",
    )
    .bind(&user_id)
    .fetch_optional(pool.get_ref())
    .await;

    let existing_user = match existing {
        Ok(Some(user)) => user,
        Ok(None) => {
            return HttpResponse::NotFound().json(serde_json::json!({
                "error": "User not found"
            }));
        }
        Err(e) => {
            eprintln!("Failed to fetch user: {}", e);
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch user"
            }));
        }
    };

    let name = body.name.as_deref().unwrap_or(&existing_user.name);
    let email = body.email.as_deref().unwrap_or(&existing_user.email);

    if name.trim().is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Name must not be empty"
        }));
    }

    if email.trim().is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Email must not be empty"
        }));
    }

    let result = sqlx::query("UPDATE users SET name = ?, email = ? WHERE id = ?")
        .bind(name.trim())
        .bind(email.trim())
        .bind(&user_id)
        .execute(pool.get_ref())
        .await;

    match result {
        Ok(_) => {
            let user = sqlx::query_as::<_, User>(
                "SELECT id, name, email, created_at, updated_at FROM users WHERE id = ?",
            )
            .bind(&user_id)
            .fetch_one(pool.get_ref())
            .await;

            match user {
                Ok(user) => HttpResponse::Ok().json(user),
                Err(e) => {
                    eprintln!("Failed to fetch updated user: {}", e);
                    HttpResponse::InternalServerError().json(serde_json::json!({
                        "error": "User updated but failed to fetch"
                    }))
                }
            }
        }
        Err(e) => {
            eprintln!("Failed to update user: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to update user"
            }))
        }
    }
}

#[delete("/users/{id}")]
async fn delete_user(pool: web::Data<MySqlPool>, path: web::Path<String>) -> impl Responder {
    let user_id = path.into_inner();

    let existing = sqlx::query_as::<_, User>(
        "SELECT id, name, email, created_at, updated_at FROM users WHERE id = ?",
    )
    .bind(&user_id)
    .fetch_optional(pool.get_ref())
    .await;

    match existing {
        Ok(Some(_)) => {}
        Ok(None) => {
            return HttpResponse::NotFound().json(serde_json::json!({
                "error": "User not found"
            }));
        }
        Err(e) => {
            eprintln!("Failed to fetch user: {}", e);
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch user"
            }));
        }
    }

    let result = sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(&user_id)
        .execute(pool.get_ref())
        .await;

    match result {
        Ok(_) => HttpResponse::Ok().json(serde_json::json!({
            "message": "User deleted successfully"
        })),
        Err(e) => {
            eprintln!("Failed to delete user: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to delete user"
            }))
        }
    }
}
