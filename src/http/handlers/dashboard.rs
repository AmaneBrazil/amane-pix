use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

pub async fn show(
    Authenticated(user): Authenticated<User>,
) -> Json<serde_json::Value> {
    Json(json!({
        "id": user.id,
        "name": user.name,
        "email": user.email
    }))
}