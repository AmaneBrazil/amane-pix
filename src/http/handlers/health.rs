use laravel::prelude::*;
use serde::Serialize;

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: &'static str,
}
pub async fn show() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "OK",
        service: "Amane do Pix",
    })
}
