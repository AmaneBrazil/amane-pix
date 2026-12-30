use laravel::model::create;

use crate::models::Wallet;

pub async fn ensure_for_user(user_id: u64) -> laravel::Result<Wallet> {
    Wallet::first_or_create(Wallet::user_id.eq(user_id), create!(Wallet { user_id, balance: 0 })).await
}

pub async fn find_by_user_id(user_id: u64) -> laravel::Result<Option<Wallet>> {
    Wallet::query().filter(Wallet::user_id.eq(user_id)).first().await
}
