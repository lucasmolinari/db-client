mod error;
mod migration;

use directories::ProjectDirs;
pub use error::StoreError;

use db_client_core::connections::{
    ConnectionPassword, ConnectionRecord, ConnectionRepository, ConnectionType,
};
use std::str::FromStr;

pub struct SQLiteConnectionRepository {
    db: rusqlite::Connection,
}

impl SQLiteConnectionRepository {
    pub fn open() -> Result<Self, StoreError> {
        let dirs = ProjectDirs::from("", "", "db-client").ok_or_else(|| {
            std::io::Error::other("could not determine application data directory")
        })?;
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

    fn list(&self) -> Result<Vec<ConnectionRecord>, Self::Error> {
        let mut stmt = self.db.prepare(
            "SELECT id, name, color, host, port, database, username, connection_type
             FROM connections
             ORDER BY id",
        )?;

        let connections = stmt.query_map([], |row| {
            Ok(ConnectionRecord {
                id: row.get(0)?,
                name: row.get(1)?,
                color: row.get(2)?,
                host: row.get(3)?,
                port: row.get(4)?,
                database: row.get(5)?,
                username: row.get(6)?,
                connection_type: connection_type_from_column(row.get(7)?),
            })
        })?;

        connections
            .collect::<Result<Vec<_>, _>>()
            .map_err(Into::into)
    }

    fn insert(
        &mut self,
        connection: ConnectionRecord,
        password: ConnectionPassword,
    ) -> Result<i64, Self::Error> {
        let tx = self.db.transaction()?;
        tx.execute(
            "INSERT INTO connections
                 (name, host, port, database, username, color, connection_type)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                connection.name,
                connection.host,
                connection.port,
                connection.database,
                connection.username,
                connection.color,
                connection.connection_type.to_string(),
            ],
        )?;

        let id = tx.last_insert_rowid();
        if let Some(pswd) = password.as_option() {
            keyring_entry(id)?.set_password(pswd)?;
        }

        tx.commit()?;
        Ok(id)
    }

    fn update(
        &mut self,
        connection: ConnectionRecord,
        password: ConnectionPassword,
    ) -> Result<i64, Self::Error> {
        let tx = self.db.transaction()?;
        let updated = tx.execute(
            "UPDATE connections
             SET name = ?1, host = ?2, port = ?3, database = ?4, username = ?5, color = ?6, connection_type = ?7
             WHERE id = ?8",
            rusqlite::params![
                connection.name,
                connection.host,
                connection.port,
                connection.database,
                connection.username,
                connection.color,
                connection.connection_type.to_string(),
                connection.id,
            ],
        )?;
        if updated == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows.into());
        }
        if let Some(pswd) = password.as_option() {
            keyring_entry(connection.id)?.set_password(pswd)?;
        }

        tx.commit()?;
        Ok(connection.id)
    }

    fn delete(&mut self, id: i64) -> Result<(), Self::Error> {
        if let Ok(entry) = keyring_entry(id) {
            // at least for now it is fine to not be able to delete the credential from the keyring when deleting a saved connection
            if let Err(error) = entry.delete_credential() {
                eprintln!("error when trying to delete credentials from connection: {error}")
            };
        };
        self.db.execute(
            "DELETE FROM connections WHERE id = ?1",
            rusqlite::params![id],
        )?;
        Ok(())
    }

    fn get(&self, id: i64) -> Result<ConnectionRecord, Self::Error> {
        self.db
            .query_row(
                "SELECT id, name, color, host, port, database, username, connection_type
             FROM connections
             WHERE id = ?1",
                rusqlite::params![id],
                |row| {
                    Ok(ConnectionRecord {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        color: row.get(2)?,
                        host: row.get(3)?,
                        port: row.get(4)?,
                        database: row.get(5)?,
                        username: row.get(6)?,
                        connection_type: connection_type_from_column(row.get(7)?),
                    })
                },
            )
            .map_err(|error| match error {
                rusqlite::Error::QueryReturnedNoRows => StoreError::NotFound(id),
                other => other.into(),
            })
    }
}

fn keyring_entry(connection_id: i64) -> Result<keyring::Entry, keyring::Error> {
    keyring::Entry::new("db-client", &format!("connection-{connection_id}"))
}

fn connection_type_from_column(value: String) -> ConnectionType {
    ConnectionType::from_str(&value).unwrap_or(ConnectionType::Unknown)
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
