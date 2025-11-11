use axum::{Router, routing::get};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(paths(hello), tags((name = "hello", description = "Hello endpoint")))]
struct ApiDoc;

/// helloエンドポイント
#[utoipa::path(
    get,
    path = "/",
    responses((status = 200, description = "hello", body = String))
)]
async fn hello() -> String {
    "hello".to_string()
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(hello))
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}
