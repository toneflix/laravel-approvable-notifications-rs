use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("approvable_notifications", |table| {
            table.id();
            table.nullable_morphs("notifier");
            table.nullable_morphs("notifiable");
            table.nullable_morphs("actionable");
            table.string("title").nullable();
            table.string("message").nullable();
            table.json("data").nullable();
            table.small_integer("status").default(1);
            table.timestamp("read_at").nullable();
            table.timestamps();
        })
        .await
}
