use app::http::handlers::dashboard;
use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::model::create;
use laravel::rate_limit::TooManyAttempts;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

fn extract_verification_link(text: &str) -> String {
    text.split_whitespace()
        .find(|word| word.starts_with("http://localhost:8000/verify-email/"))
        .expect("Link de verificação não encontrado")
        .to_owned()
}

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

#[laravel::test]
async fn tampered_verification_link_is_rejected(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let user = create!(User {
        name: "Testador",
        email: "tampered@teste.com",
        password: "SenhaDoTester123"
    })
    .await?;

    app.post("/verify-email").acting_as(&user).await.assert_redirect();

    let emails = mail.queued::<VerificationEmail>();
    assert_eq!(emails.len(), 1);

    let text = emails[0].text().unwrap();
    let link = extract_verification_link(text);

    // Modificamos um caractere do hash presente na URL.
    let (path, query) = link.split_once('?').expect("URL assinada deveria possuir query string");

    let (prefix, hash) = path.rsplit_once('/').expect("Hash não encontrado no caminho");

    let mut tampered_hash = hash.to_owned();
    let last_char = tampered_hash.pop().expect("Hash vazio");

    tampered_hash.push(if last_char == '0' { '1' } else { '0' });

    let tampered_link = format!("{prefix}/{tampered_hash}?{query}");

    app.get(&tampered_link).acting_as(&user).await.assert_forbidden();

    let persisted_user = User::query()
        .filter(User::email.eq("tampered@teste.com"))
        .first_or_fail()
        .await?;

    assert!(
        persisted_user.email_verified_at.is_none(),
        "Um link adulterado não pode verificar o e-mail"
    );

    Ok(())
}

#[laravel::test]
async fn verified_user_does_not_receive_another_verification_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let user = create!(User {
        name: "Testador",
        email: "verified@teste.com",
        password: "SenhaDoTester123",
        email_verified_at: Some(laravel::now()),
    })
    .await?;

    app.post("/verify-email").acting_as(&user).await.assert_redirect();

    let emails = mail.queued::<VerificationEmail>();

    assert!(
        emails.is_empty(),
        "Usuários já verificados não devem receber novos links"
    );

    Ok(())
}

#[laravel::test]
async fn user_can_reuse_verification_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let user = create!(User {
        name: "Testador",
        email: "reusable@teste.com",
        password: "SenhaDoTester123"
    })
    .await?;

    app.post("/verify-email").acting_as(&user).await.assert_redirect();

    let emails = mail.queued::<VerificationEmail>();
    assert_eq!(emails.len(), 1);

    let text = emails[0].text().unwrap();
    let link = extract_verification_link(text);

    // Primeira utilização.
    app.get(&link)
        .acting_as(&user)
        .await
        .assert_redirect_to_route(dashboard::show, ());

    // Segunda utilização da mesma URL.
    app.get(&link)
        .acting_as(&user)
        .await
        .assert_redirect_to_route(dashboard::show, ());

    let persisted_user = User::query()
        .filter(User::email.eq("reusable@teste.com"))
        .first_or_fail()
        .await?;

    assert!(
        persisted_user.email_verified_at.is_some(),
        "O e-mail deve continuar verificado após reutilizar o link"
    );

    Ok(())
}

#[laravel::test]
async fn user_cannot_verify_another_users_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let owner = create!(User {
        name: "Dono",
        email: "owner@teste.com",
        password: "SenhaDoTester123"
    })
    .await?;

    let other_user = create!(User {
        name: "Outro",
        email: "other@teste.com",
        password: "SenhaDoTester123"
    })
    .await?;

    app.post("/verify-email").acting_as(&owner).await.assert_redirect();

    let emails = mail.queued::<VerificationEmail>();
    assert_eq!(emails.len(), 1);

    let text = emails[0].text().unwrap();
    let link = extract_verification_link(text);

    app.get(&link).acting_as(&other_user).await.assert_forbidden();

    let owner_after = User::query()
        .filter(User::email.eq("owner@teste.com"))
        .first_or_fail()
        .await?;

    let other_after = User::query()
        .filter(User::email.eq("other@teste.com"))
        .first_or_fail()
        .await?;

    assert!(owner_after.email_verified_at.is_none());
    assert!(other_after.email_verified_at.is_none());

    Ok(())
}

#[laravel::test]
async fn verification_link_expires_after_60_minutes(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let user = create!(User {
        name: "Testador",
        email: "expired@teste.com",
        password: "SenhaDoTester123"
    })
    .await?;

    app.post("/verify-email").acting_as(&user).await.assert_redirect();

    let emails = mail.queued::<VerificationEmail>();

    assert_eq!(emails.len(), 1);

    let text = emails[0]
        .text()
        .expect("O e-mail de verificação deveria ter conteúdo de texto");

    let link = extract_verification_link(text);

    app.travel(61.minutes());

    app.get(&link).acting_as(&user).await.assert_forbidden();

    let persisted_user = User::query()
        .filter(User::email.eq("expired@teste.com"))
        .first_or_fail()
        .await?;

    assert!(
        persisted_user.email_verified_at.is_none(),
        "O link de verificação expirado não deve verificar o e-mail"
    );

    Ok(())
}

#[laravel::test]
async fn user_cannot_resend_verification_email_too_many_times(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let user = create!(User {
        name: "Testador",
        email: "resend@teste.com",
        password: "SenhaDoTester123"
    })
    .await?;

    for _ in 0..6 {
        app.post("/verify-email").acting_as(&user).await.assert_redirect();
    }

    let emails = mail.queued::<VerificationEmail>();
    assert_eq!(emails.len(), 6);

    app.post("/verify-email")
        .acting_as(&user)
        .await
        .assert_status(429)
        .assert_error::<TooManyAttempts>();

    Ok(())
}
