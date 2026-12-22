use app::http::handlers::dashboard;
use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn user_can_verify_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let user = create!(User {
        name: "Testador",
        email: "teste@teste.com",
        password: "SenhaDoTester123"
    })
    .await?;

    assert!(
        user.email_verified_at.is_none(),
        "O usuário não deveria estar verificado inicialmente"
    );

    app.post("/verify-email").acting_as(&user).await.assert_redirect();

    let emails = mail.queued::<VerificationEmail>();

    assert_eq!(
        emails.len(),
        1,
        "Esperava-se que um e-mail de verificação fosse enviado"
    );

    let text = emails[0].text().unwrap();

    let link = text
        .split_whitespace()
        .find(|word| word.starts_with("http://localhost:8000/verify-email/"))
        .expect("Link de verificação não encontrado");

    app.get(link)
        .acting_as(&user)
        .await
        .assert_redirect_to_route(dashboard::show, ());

    let verified_user = User::query()
        .filter(User::email.eq("teste@teste.com"))
        .first_or_fail()
        .await?;

    assert!(
        verified_user.email_verified_at.is_some(),
        "O usuário não foi verificado"
    );

    Ok(())
}
