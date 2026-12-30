use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{User, WalletTransaction};

#[model]
pub struct Wallet {
    pub id: u64,
    pub user_id: u64,
    pub balance: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,

    #[has_many]
    pub transactions: HasMany<WalletTransaction>,
}
