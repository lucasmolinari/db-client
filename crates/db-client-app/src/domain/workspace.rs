use db_client_core::CatalogNode;
use db_client_drivers::ConnectedDriver;

#[derive(Default)]
pub(crate) struct Workspace {
    pub(crate) connections: Vec<ConnectionState>,
    pub(crate) active: Option<i64>,
}

impl Workspace {
    pub(crate) fn get_connection(&self, id: &i64) -> Option<&ConnectionState> {
        self.connections.iter().find(|c| &c.id == id)
    }

    pub(crate) fn get_connection_driver(&self, id: &i64) -> Option<ConnectedDriver> {
        Some(self.get_connection(id)?.driver.clone())
    }

    pub(crate) fn add_connection(
        &mut self,
        id: i64,
        driver: ConnectedDriver,
        catalog: Vec<CatalogNode>,
    ) {
        self.connections.push(ConnectionState {
            id,
            driver,
            catalog,
        });
        self.active = Some(id);
    }

    pub(crate) fn remove_connection(&mut self, id: i64) -> bool {
        let before = self.connections.len();

        self.connections.retain(|c| c.id != id);
        if self.active == Some(id) {
            self.active = self.connections.last().map(|c| c.id);
        }

        self.connections.len() < before
    }

    pub(crate) fn is_connected(&self, id: &i64) -> bool {
        self.connections.iter().any(|c| &c.id == id)
    }
}

#[derive(Debug)]
pub(crate) struct ConnectionState {
    pub(crate) id: i64,
    pub(crate) driver: ConnectedDriver,
    pub(crate) catalog: Vec<CatalogNode>,
}
