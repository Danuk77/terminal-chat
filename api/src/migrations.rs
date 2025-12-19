use anyhow::{Context, Result};
use tokio_postgres::NoTls;

mod embedded {
    use refinery::embed_migrations;
    embed_migrations!("migrations");
}

pub const CONNECTION_STRING: &str = "postgres://postgres:devchat@localhost:5432/postgres";

pub async fn run_migrations() -> Result<()> {
    // NOTE: We will use postgres tokio to run migrations only.
    // Afterwards, we will use sqlx to handle the connection pool
    // TODO: Read from configuration
    let (mut client, connection) = tokio_postgres::connect(CONNECTION_STRING, NoTls)
        .await
        .context("Could not connect to postgres")?;

    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("connection error: {}", e);
        }
    });

    embedded::migrations::runner()
        .run_async(&mut client)
        .await?;

    Ok(())
}
