mod error;
mod migration;

use directories::ProjectDirs;
pub use error::StoreError;

use db_client_core::{ConnectionPassword, ConnectionRecord, ConnectionRepository, ConnectionType};
use std::str::FromStr;
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct SQLiteConnectionRepository {
    db: rusqlite::Connection,
    credential_service: String,
}

impl SQLiteConnectionRepository {
    pub fn open() -> Result<Self, StoreError> {
        let dirs = ProjectDirs::from("", "", "mosaic").ok_or_else(|| {
            std::io::Error::other("could not determine application data directory")
        })?;
        let directory = dirs.data_local_dir();
        std::fs::create_dir_all(directory)?;

        let path = directory.join("store.sqlite3");

        let mut db = rusqlite::Connection::open(path)?;
        migration::migrate(&mut db)?;

        Ok(Self {
            db,
            credential_service: "mosaic".to_string(),
        })
    }

    pub fn in_memory() -> Result<Self, StoreError> {
        let mut db = rusqlite::Connection::open_in_memory()?;
        migration::migrate(&mut db)?;

        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let credential_service = format!("mosaic-{}", COUNTER.fetch_add(1, Ordering::Relaxed));

        Ok(Self {
            db,
            credential_service,
        })
    }
}

fn keyring_entry(service: &str, connection_id: i64) -> Result<keyring::Entry, keyring::Error> {
    keyring::Entry::new(service, &format!("connection-{connection_id}"))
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
                color: color_from_column(row.get(2)?),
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
                connection.color.unwrap_or_default(),
                connection.connection_type.to_string(),
            ],
        )?;

        let id = tx.last_insert_rowid();
        if let Some(pswd) = password.as_option() {
            keyring_entry(&self.credential_service, id)?.set_password(pswd)?;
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
                connection.color.unwrap_or_default(),
                connection.connection_type.to_string(),
                connection.id,
            ],
        )?;
        if updated == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows.into());
        }
        if let Some(pswd) = password.as_option() {
            keyring_entry(&self.credential_service, connection.id)?.set_password(pswd)?;
        }

        tx.commit()?;
        Ok(connection.id)
    }

    fn delete(&mut self, id: i64) -> Result<(), Self::Error> {
        if let Ok(entry) = keyring_entry(&self.credential_service, id) {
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
                        color: color_from_column(row.get(2)?),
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

    fn get_password(&self, id: i64) -> Result<ConnectionPassword, Self::Error> {
        match keyring_entry(&self.credential_service, id)?.get_password() {
            Ok(p) => Ok(ConnectionPassword::new(p)),
            Err(keyring::Error::NoEntry) => Ok(ConnectionPassword::none()),
            Err(err) => Err(err.into()),
        }
    }
}

fn connection_type_from_column(value: String) -> ConnectionType {
    ConnectionType::from_str(&value).unwrap_or(ConnectionType::Unknown)
}

fn color_from_column(value: String) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_uppercase())
}

#[cfg(test)]
mod tests {
    use super::SQLiteConnectionRepository;
    use db_client_core::{
        ConnectionPassword, ConnectionRecord, ConnectionRepository, ConnectionType,
    };

    fn record(name: &str) -> ConnectionRecord {
        ConnectionRecord {
            id: 0,
            name: name.to_string(),
            color: Some("#8A6A4A".to_string()),
            host: "localhost".to_string(),
            port: 5432,
            database: "app".to_string(),
            username: "dev".to_string(),
            connection_type: ConnectionType::PSQL,
        }
    }

    #[test]
    fn open_creates_database_file() {
        let repository = SQLiteConnectionRepository::open().unwrap();
        let database_path = repository.db.path().unwrap();

        assert!(std::path::Path::new(database_path).is_file());
    }

    #[test]
    fn insert_then_get_returns_the_record() {
        let mut repository = SQLiteConnectionRepository::in_memory().unwrap();

        let id = repository
            .insert(record("local"), ConnectionPassword::none())
            .unwrap();

        let stored = repository.get(id).unwrap();

        assert_eq!(stored.id, id);
        assert_eq!(stored.name, "local");
        assert_eq!(stored.host, "localhost");
        assert_eq!(stored.port, 5432);
        assert_eq!(stored.database, "app");
        assert_eq!(stored.username, "dev");
        assert_eq!(stored.color, Some("#8A6A4A".to_string()));
        assert_eq!(stored.connection_type, ConnectionType::PSQL);
    }

    #[test]
    fn missing_color_is_read_as_none() {
        let mut repository = SQLiteConnectionRepository::in_memory().unwrap();
        let mut connection = record("uncolored");
        connection.color = None;

        let id = repository
            .insert(connection, ConnectionPassword::none())
            .unwrap();

        assert_eq!(repository.get(id).unwrap().color, None);
    }

    #[test]
    fn list_returns_inserted_connections_in_id_order() {
        let mut repository = SQLiteConnectionRepository::in_memory().unwrap();

        repository
            .insert(record("first"), ConnectionPassword::none())
            .unwrap();
        repository
            .insert(record("second"), ConnectionPassword::none())
            .unwrap();

        let stored = repository.list().unwrap();
        let names: Vec<&str> = stored.iter().map(|c| c.name.as_str()).collect();

        assert_eq!(names, ["first", "second"]);
    }

    #[test]
    fn update_changes_the_stored_record() {
        let mut repository = SQLiteConnectionRepository::in_memory().unwrap();
        let id = repository
            .insert(record("before"), ConnectionPassword::none())
            .unwrap();

        let mut updated = repository.get(id).unwrap();
        updated.name = "after".to_string();
        updated.host = "db.internal".to_string();
        updated.port = 5433;
        updated.connection_type = ConnectionType::PSQL;

        repository
            .update(updated, ConnectionPassword::none())
            .unwrap();

        let stored = repository.get(id).unwrap();
        assert_eq!(stored.name, "after");
        assert_eq!(stored.host, "db.internal");
        assert_eq!(stored.port, 5433);
    }

    #[test]
    fn update_of_missing_connection_fails() {
        let mut repository = SQLiteConnectionRepository::in_memory().unwrap();

        let result = repository.update(record("ghost"), ConnectionPassword::none());

        assert!(matches!(result, Err(crate::StoreError::Sqlite(_))));
    }

    #[test]
    fn get_of_missing_connection_reports_not_found() {
        let repository = SQLiteConnectionRepository::in_memory().unwrap();

        let result = repository.get(1);

        assert!(matches!(result, Err(crate::StoreError::NotFound(1))));
    }

    #[test]
    fn delete_removes_the_connection() {
        let mut repository = SQLiteConnectionRepository::in_memory().unwrap();
        let id = repository
            .insert(record("doomed"), ConnectionPassword::none())
            .unwrap();

        repository.delete(id).unwrap();

        assert!(repository.list().unwrap().is_empty());
    }

    #[test]
    fn unknown_connection_type_is_read_as_unknown() {
        let mut repository = SQLiteConnectionRepository::in_memory().unwrap();
        let id = repository
            .insert(record("mystery"), ConnectionPassword::none())
            .unwrap();

        repository
            .db
            .execute(
                "UPDATE connections SET connection_type = 'conn' WHERE id = ?1",
                rusqlite::params![id],
            )
            .unwrap();

        assert_eq!(
            repository.get(id).unwrap().connection_type,
            ConnectionType::Unknown
        );
    }

    #[test]
    fn password_is_stored_in_the_credential_service() {
        let mut repository = SQLiteConnectionRepository::in_memory().unwrap();

        let id = repository
            .insert(record("secured"), ConnectionPassword::new("s3cret"))
            .unwrap();

        let entry =
            keyring::Entry::new(&repository.credential_service, &format!("connection-{id}"))
                .unwrap();
        assert_eq!(entry.get_password().unwrap(), "s3cret");

        repository.delete(id).unwrap();
        assert!(entry.get_password().is_err());
    }

    #[test]
    fn insert_without_password_stores_no_credential() {
        let mut repository = SQLiteConnectionRepository::in_memory().unwrap();

        let with_password = repository
            .insert(record("with"), ConnectionPassword::new("s3cret"))
            .unwrap();
        let without_password = repository
            .insert(record("without"), ConnectionPassword::none())
            .unwrap();

        let entry = keyring::Entry::new(
            &repository.credential_service,
            &format!("connection-{without_password}"),
        )
        .unwrap();
        assert!(entry.get_password().is_err());

        let entry = keyring::Entry::new(
            &repository.credential_service,
            &format!("connection-{with_password}"),
        )
        .unwrap();
        assert_eq!(entry.get_password().unwrap(), "s3cret");
    }
}
