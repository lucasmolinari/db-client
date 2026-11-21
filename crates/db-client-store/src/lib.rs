mod error;
mod migration;

pub use error::StoreError;
use directories::ProjectDirs;

use db_client_core::connections::{ConnectionRepository, Connection};

pub struct SQLiteConnectionRepository {
    db: rusqlite::Connection,
}

impl SQLiteConnectionRepository {
    pub fn open() -> Result<Self, StoreError> {
        let dirs = ProjectDirs::from("", "", "db-client")
            .ok_or_else(|| std::io::Error::other("could not determine application data directory"))?;
        let directory = dirs.data_local_dir();
        std::fs::create_dir_all(directory)?;

        let path = directory.join("store.sqlite3");

        let mut db = rusqlite::Connection::open(path)?;
        migration::migrate(&mut db)?;

        Ok(Self { db })
    }
}

impl ConnectionRepository for SQLiteConnectionRepository {
    type Error = StoreError;

    fn list(&self) -> Result<Vec<Connection>, Self::Error> {
        let mut stmt = self.db.prepare(
            "SELECT id, name, color, host, port, database, username
             FROM connections
             ORDER BY id"
        )?;

        let connections = stmt.query_map([], |row| {
            Ok(Connection {
                id: row.get(0)?,
                name: row.get(1)?,
                color: row.get(2)?,
                host: row.get(3)?,
                port: row.get(4)?,
                database: row.get(5)?,
                username: row.get(6)?,
            })
        })?;

        connections.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    fn insert(&mut self, connection: Connection, password: &str) -> Result<i64, Self::Error> {
        let tx = self.db.transaction()?;
        tx.execute(
            "INSERT INTO connections
                 (name, host, port, database, username, color)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                connection.name,
                connection.host,
                connection.port,
                connection.database,
                connection.username,
                connection.color,
            ],
        )?;

        let id = tx.last_insert_rowid();
        keyring::Entry::new("db-client", &format!("connection-{id}"))?.set_password(password)?;

        tx.commit()?;
        Ok(id)
    }
}

#[cfg(test)]
mod tests {
    use super::SQLiteConnectionRepository;

    #[test]
    fn open_creates_database_file() {
        let repository = SQLiteConnectionRepository::open().unwrap();
        let database_path = repository.db.path().unwrap();

        assert!(std::path::Path::new(database_path).is_file());
    }
}
