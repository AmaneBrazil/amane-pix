use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Wallet;

#[model(table = "wallet_transactions")]
pub struct WalletTransaction {
    pub id: u64,
    pub wallet_id: u64,

    pub transaction_type: String,
    pub amount: i64,
    pub balance_after_transaction: i64,
    pub description: Option<String>,

    #[default]
    pub created_at: Timestamp,

    #[belongs_to]
    pub wallet: BelongsTo<Wallet>,
}
