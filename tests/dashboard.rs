use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guest_cannot_access_dashboard(app: Application) {
    app.get("/dashboard").await.assert_unauthorized();
}

#[laravel::test]
async fn authenticated_user_can_access_dashboard(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Amane",
        email: "amane@example.com",
        password: "SenhaForte123",
        email_verified_at: Some(laravel::now().timestamp()),
    })
    .await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({
            "name": "Amane",
            "email": "amane@example.com",
            "id": user.id
        }));

    Ok(())
}
