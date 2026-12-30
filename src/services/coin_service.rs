use laravel::db;
use laravel::errors::Status;
use laravel::model::create;

use crate::models::{Wallet, WalletTransaction};

#[derive(Debug, thiserror::Error, Status)]
pub enum CoinError {
    #[error("A quantidade de Amane Coins é insuficiente para a transação.")]
    #[status(409)]
    InsufficientBalance,

    #[error("A quantidade de Amane Coins deve ser maior que zero.")]
    #[status(422)]
    InvalidAmount,

    #[error("O saldo excede o limite suportado.")]
    #[status(409)]
    BalanceOverflow,

    #[error("Carteira não encontrada.")]
    #[status(404)]
    WalletNotFound,

    #[error("Identificador de carteira inválido.")]
    #[status(400)]
    InvalidIdentifier,
}

#[derive(Clone, Copy)]
pub enum TransactionType {
    Credit,
    Debit,
}

impl TransactionType {
    fn as_str(&self) -> &'static str {
        match self {
            TransactionType::Credit => "credit",
            TransactionType::Debit => "debit",
        }
    }
}

#[derive(db::FromRow)]
struct UpdatedWallet {
    pub id: u64,
    pub balance: i64,
}

pub async fn credit(user_id: u64, amount: i64, description: Option<&str>) -> laravel::Result<WalletTransaction> {
    apply_movement(user_id, amount, description, TransactionType::Credit).await
}

pub async fn debit(user_id: u64, amount: i64, description: Option<&str>) -> laravel::Result<WalletTransaction> {
    apply_movement(user_id, amount, description, TransactionType::Debit).await
}

pub async fn apply_movement(
    user_id: u64,
    amount: i64,
    description: Option<&str>,
    transaction_type: TransactionType,
) -> laravel::Result<WalletTransaction> {
    if amount <= 0 {
        return Err(CoinError::InvalidAmount.into());
    }

    let user_id = i64::try_from(user_id).map_err(|_| CoinError::InvalidIdentifier)?;

    db::transaction(async |tx| {
        let max_balance= i64::MAX;

        let updated_wallet = match transaction_type {
            TransactionType::Credit => {
                db::query!(
                    tx,
                    "UPDATE wallets SET balance = balance + {amount}, updated_at = CURRENT_TIMESTAMP WHERE user_id = {user_id} AND balance <= {max_balance} - {amount} RETURNING id, balance",
                )
                .update_returning_as::<UpdatedWallet>()
                .await?
            }

            TransactionType::Debit => {
                db::query!(
                    tx,
                    "UPDATE wallets
                     SET balance = balance - {amount},
                         updated_at = CURRENT_TIMESTAMP
                     WHERE user_id = {user_id}
                       AND balance >= {amount}
                     RETURNING id, balance"
                )
                .update_returning_as::<UpdatedWallet>()
                .await?
            }
        };

        let Some(updated_wallet) = updated_wallet else {
            let wallet_exists = db::query!(
                tx,
                "SELECT id FROM wallets WHERE user_id = {user_id}"
            )
            .select_one()
            .await?
            .is_some();

            if !wallet_exists {
                return Err(CoinError::WalletNotFound.into());
            }

            return match transaction_type {
                TransactionType::Credit => Err(CoinError::BalanceOverflow.into()),
                TransactionType::Debit => Err(CoinError::InsufficientBalance.into()),
            };
        };

        let wallet_id = u64::try_from(updated_wallet.id)
            .map_err(|_| CoinError::InvalidIdentifier)?;

        let transaction = create!(WalletTransaction {
            wallet_id,
            transaction_type: transaction_type.as_str().to_owned(),
            amount,
            balance_after_transaction: updated_wallet.balance,
            description: description.map(|s| s.to_owned()),
        })
        .await?;

        Ok(transaction)
    })
    .await
}

pub async fn user_history(user_id: u64) -> laravel::Result<Vec<WalletTransaction>> {
    let wallet = Wallet::query()
        .filter(Wallet::user_id.eq(user_id))
        .first()
        .await?
        .ok_or(CoinError::WalletNotFound)?;

    WalletTransaction::query()
        .filter(WalletTransaction::wallet_id.eq(wallet.id))
        .order_by(WalletTransaction::created_at.desc())
        .get()
        .await
}
