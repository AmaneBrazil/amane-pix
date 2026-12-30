use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("wallets", |table| {
            table.id();

            table
                .foreign_id("user_id")
                .constrained()
                .restrict_on_delete();

            table.big_integer("balance").default(0);

            table.unique(["user_id"]);

            table.check("wallets_balance_non_negative", col("balance").ge(0),);

            table.timestamps();
        })
        .await
}
