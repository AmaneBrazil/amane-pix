use app::models::User;
use laravel::testing::prelude::*;

const REGISTER_URL: &str = "/api/v1/register";

#[laravel::test]
async fn user_can_register(app: Application) {
    app.post(REGISTER_URL)
        .json(json!({
            "name": "Amane",
            "email": "amane@example.com",
            "password": "SenhaForte123!",
            "password_confirmation": "SenhaForte123!"
        }))
        .await
        .assert_created()
        .assert_json(json!({
            "message": "Usuário cadastrado com sucesso!",
            "user": {
                "id": 1,
                "name": "Amane",
                "email": "amane@example.com"
            }
        }));

    app.assert_database_has(
        "users",
        json!({
            "email": "amane@example.com",
            "name": "Amane"
        }),
    ).await;    
}

#[laravel::test]
async fn user_cannot_register_with_duplicate_email(app: Application) {
    let payload = json!({
        "name": "Amane",
        "email": "amane@example.com",
        "password": "SenhaForte123!",
        "password_confirmation": "SenhaForte123!"
    });

    app.post(REGISTER_URL)
        .json(payload.clone())
        .await
        .assert_created();

    app.post(REGISTER_URL)
        .json(payload)
        .await
        .assert_invalid(&["email"]);

    app.assert_database_count("users", 1).await;
}

#[laravel::test]
async fn registration_requires_valid_email(app: Application) {
    app.post(REGISTER_URL)
        .json(json!({
            "name": "Amane",
            "email": "email-invalido",
            "password": "SenhaForte123!",
            "password_confirmation": "SenhaForte123!"
        }))
        .await
        .assert_invalid(&["email"]);

    app.assert_database_count("users", 0).await;
}

#[laravel::test]
async fn registration_requires_password_confirmation(app: Application) {
    app.post(REGISTER_URL)
        .json(json!({
            "name": "Amane",
            "email": "amane@example.com",
            "password": "SenhaForte123!",
            "password_confirmation": "OutraSenha123!"
        }))
        .await
        .assert_invalid(&["password"]);

    app.assert_database_count("users", 0).await;
}

#[laravel::test]
async fn registration_stores_a_valid_password_hash(
    app: Application,
) -> laravel::Result<()> {
    let password = "SenhaForte123!";

    app.post(REGISTER_URL)
        .json(json!({
            "name": "Amane",
            "email": "hash@example.com",
            "password": password,
            "password_confirmation": password
        }))
        .await
        .assert_created();

    let user = User::query()
        .filter(User::email.eq("hash@example.com"))
        .first_or_fail()
        .await?;

    assert_ne!(user.password.as_str(), password);

    assert!(
        laravel::hash::check(password, user.password.as_str()).await,
        "A senha original deveria corresponder ao hash armazenado"
    );

    assert!(
        !laravel::hash::check("senha-incorreta", user.password.as_str()).await,
        "Uma senha incorreta não deveria corresponder ao hash"
    );

    Ok(())
}