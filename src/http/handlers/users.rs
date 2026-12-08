use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    pub name: String,

    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,

    #[validate(required, password, confirmed)]
    pub password: Password,
}
pub async fn register(
    Valid(input): Valid<Register>,
) -> laravel::Result<(laravel::axum::http::StatusCode, Json<serde_json::Value>)> {
    let user = create!(User {
        name: &input.name,
        email: &input.email,
        password: &input.password
    })
    .await?;

    Ok((
        laravel::axum::http::StatusCode::CREATED,
        Json(json!({
            "message": "Usuário cadastrado com sucesso!",
            "user": {
                "id": user.id,
                "name": user.name,
                "email": user.email
            }
        })),
    ))
}
