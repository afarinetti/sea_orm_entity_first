use seaorm_entity_first::connect;

use seaorm_entity_first::entity::{comment, post, user};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = connect().await?;

    db.get_schema_builder()
        .register(user::Entity)
        .register(post::Entity)
        .register(comment::Entity)
        .sync(db) // synchronize the schema with database,
        // will create missing tables, columns, indexes, foreign keys.
        // this operation is addition only, will not drop anything.
        .await?;

    Ok(())
}
