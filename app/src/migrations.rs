use anyhow::Result;
use rusqlite::Connection;

mod embedded {
    use refinery::embed_migrations;
    embed_migrations!("db/migrations");
}

pub fn run_migrations(db_path: &str) -> Result<()> {
    let mut connection = Connection::open(db_path)?;
    embedded::migrations::runner().run(&mut connection)?;
    Ok(())
}
