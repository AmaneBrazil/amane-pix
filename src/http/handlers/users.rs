use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::model::create;
use laravel::{db, prelude::*};

use crate::models::User;

use crate::services::wallet_service;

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
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(input): Valid<Register>,
) -> laravel::Result<Redirect> {
    let user = db::transaction(async |_| {
        let new_user = create!(User {
            name: &input.name,
            email: &input.email,
            password: &input.password
        })
        .await?;

        wallet_service::ensure_for_user(new_user.id).await?;

        Ok(new_user)
    })
    .await?;

    auth.login(&user).await?;

    verification.send_link(&user).await?;

    Ok(Redirect::to("/verify-email"))
}
