use laravel::db::seeder;

use crate::models::User;

use crate::services::wallet_service;

#[seeder]
pub async fn wallets() -> laravel::Result<()> {
    // Create wallets for existing users
    let users = User::all().await?;
    for user in users {
        wallet_service::ensure_for_user(user.id).await?;
    }
    Ok(())
}
