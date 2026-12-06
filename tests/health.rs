use laravel::testing::prelude::*;

#[laravel::test]
async fn health_endpoint_returns_successful_response(app: Application) {
    app.get("/api/v1/health").await.assert_ok().assert_json(json!({
        "status": "OK",
        "service": "Amane do Pix"
    }));
}
