use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("telegraph_bots", |table| {
        table.id();
        table.string("token").unique();
        table.string("name").nullable();
        table.timestamp("created_at").nullable();
        table.timestamp("updated_at").nullable();
    }).await?;
    tx.schema().create("telegraph_chats", |table| {
        table.id();
        table.string("chat_id");
        table.string("name");
        table.string("type").nullable();
        table.jsonb("from_user").nullable();
        table.foreign_id("telegraph_bot_id").constrained().cascade_on_delete();
        table.timestamp("created_at").nullable();
        table.timestamp("updated_at").nullable();
        table.unique(["chat_id", "telegraph_bot_id"]);
    }).await
}
