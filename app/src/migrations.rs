use anyhow::Result;
use rusqlite::Connection;

mod embedded {
    use refinery::embed_migrations;
    embed_migrations!("db/migrations");
}

pub fn run_migrations() -> Result<()> {
    let mut connection = Connection::open("db/db.db")?;
    embedded::migrations::runner().run(&mut connection)?;
    Ok(())
}
