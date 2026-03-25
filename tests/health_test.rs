use actix_web::{test, App};
use test_api::configure_app;

#[actix_rt::test]
async fn health_returns_200() {
    let app = test::init_service(
        App::new().configure(configure_app),
    )
    .await;

    let req = test::TestRequest::get().uri("/health").to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 200);
}

#[actix_rt::test]
async fn health_returns_status_ok_body() {
    let app = test::init_service(
        App::new().configure(configure_app),
    )
    .await;

    let req = test::TestRequest::get().uri("/health").to_request();
    let body: serde_json::Value = test::call_and_read_body_json(&app, req).await;

    assert_eq!(body, serde_json::json!({"status": "ok"}));
}
