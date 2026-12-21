use laravel::auth::{Authenticated, EmailVerification, MustVerifyEmail};
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::auth::page(verification_notice)]
pub async fn notice(user: Authenticated<User>) -> String {
    if user.has_verified_email() {
        return "Seu E-mail já foi verificado.".to_string();
    }

    format!(
        "Olá, {}! Enviamos um link de confirmação para {}. Confira sua caixa de entrada.",
        user.name, user.email
    )
}

pub async fn resend(user: Authenticated<User>, verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::intended(dashboard::show, ()));
    }

    verification.send_link(&user).await?;

    Ok(Redirect::back().with("status", "Enviamos um link novo de verificação para o seu e-mail"))
}

#[laravel::auth::page(verify_email)]
pub async fn verify(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    verification.verify().await?;

    Ok(Redirect::intended(dashboard::show, ()).with("status", "Seu e-mail foi verificado com sucesso!"))
}
