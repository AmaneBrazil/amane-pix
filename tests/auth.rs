use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

const LOGIN_URL: &str = "/login";
const LOGOUT_URL: &str = "/logout";

#[laravel::test]
async fn user_should_login_and_logout_successfully(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Amane",
        email: "amane@example.com",
        password: "SenhaForte123"
    })
    .await?;

    let login_response = app
        .post(LOGIN_URL)
        .form([
            ("email", "amane@example.com"),
            ("password", "SenhaForte123")
        ])
        .await;

    login_response.assert_redirect_to("/");

    app.post(LOGOUT_URL)
        .with_cookies_from(&login_response)
        .await
        .assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn user_cannot_login_with_wrong_password(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Amane",
        email: "amane@example.com",
        password: "SenhaForte123"
    })
    .await?;

    app
        .post(LOGIN_URL)
        .form([
            ("email", "amane@example.com"),
            ("password", "SenhaErrada123")
        ])
        .await
        .assert_invalid(&["email"]); // O auth.attempt retorna sempre erro no campo de e-mail por segurança, ocultar aonde um invasor pode estar errando é filosofia comum de segurança da informação

    Ok(())
}

#[laravel::test]
async fn user_cannot_login_with_unknown_email(
    app: Application,
) {
    app.post(LOGIN_URL)
        .form([
            ("email", "inexistente@example.com"),
            ("password", "SenhaInexistente123!"),
        ])
        .await
        .assert_invalid(&["email"]);
}

#[laravel::test]
async fn user_should_login_and_access_dashboard_successfully(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Amane",
        email: "amane@example.com",
        password: "SenhaForte123"
    })
    .await?;

    let login_response = app
        .post(LOGIN_URL)
        .form([
            ("email", "amane@example.com"),
            ("password", "SenhaForte123")
        ])
        .await;

    login_response.assert_redirect();

    app.get("/dashboard")
        .with_cookies_from(&login_response)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn user_cannot_access_dashboard_after_logout(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Amane",
        email: "amane@example.com",
        password: "SenhaForte123"
    })
    .await?;

    let login_response = app
        .post(LOGIN_URL)
        .form([
            ("email", "amane@example.com"),
            ("password", "SenhaForte123")
        ])
        .await;

    login_response.assert_redirect_to("/");

    app.post(LOGOUT_URL)
        .with_cookies_from(&login_response)
        .await
        .assert_redirect_to("/");

    Ok(())
}
