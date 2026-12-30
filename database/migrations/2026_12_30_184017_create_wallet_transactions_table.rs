use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("wallet_transactions", |table| {
            table.id();

            table
                .foreign_id("wallet_id")
                .constrained()
                .restrict_on_delete();

            table.enumeration("transaction_type", ["credit", "debit"]);

            table.big_integer("amount");

            table.big_integer("balance_after_transaction");

            table.text("description").nullable();

            table.timestamp("created_at").use_current();
        })
        .await
}
