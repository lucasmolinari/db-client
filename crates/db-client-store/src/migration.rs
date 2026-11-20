use crate::StoreError;

const MIGRATIONS: &[&str] = &[
    include_str!("migrations/0001_initial.sql"),
];

pub fn migrate(db: &mut rusqlite::Connection) -> Result<(), StoreError> {
    let version: i64 =
        db.pragma_query_value(None, "user_version", |row| row.get(0))?;

    if version < 0 || version > MIGRATIONS.len() as i64 {
        return Err(StoreError::UnsupportedSchemaVersion(version));
    }

    for (index, sql) in MIGRATIONS.iter().enumerate().skip(version as usize) {
        let transaction = db.transaction()?;
        transaction.execute_batch(sql)?;
        transaction.pragma_update(None, "user_version", (index + 1) as i64)?;
        transaction.commit()?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{MIGRATIONS, migrate};

    #[test]
    fn applies_migrations_and_updates_schema_version() {
        let mut db = rusqlite::Connection::open_in_memory().unwrap();

        migrate(&mut db).unwrap();

        let version: i64 = db
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();

        assert_eq!(version, MIGRATIONS.len() as i64);
        assert!(db.table_exists(None, "connections").unwrap());
    }
}
