use db_client_core::{CatalogNode, TableData, TableInfo};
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

    pub(crate) fn get_mutable_connection(&mut self, id: &i64) -> Option<&mut ConnectionState> {
        self.connections.iter_mut().find(|c| &c.id == id)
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
            tabs: vec![],
            active_tab: None,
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

    pub(crate) fn open_table_tab(
        &mut self,
        connection_id: &i64,
        info: &TableInfo,
        data: TableData,
    ) {
        let Some(connection) = self.get_mutable_connection(connection_id) else {
            return;
        };

        let tab = Tab::new_table_tab(data, info);
        let id = tab.id.clone();
        if !connection.has_tab(&id) {
            connection.tabs.push(tab);
        }
        connection.active_tab = Some(id);
    }

    pub(crate) fn focus_table_tab(&mut self, connection_id: &i64, info: &TableInfo) -> bool {
        let Some(connection) = self.get_mutable_connection(connection_id) else {
            return false;
        };

        let id = TabId::table_id(info);
        if connection.tabs.iter().any(|t| t.id == id) {
            connection.active_tab = Some(id);
            return true;
        }

        false
    }

    pub(crate) fn close_tab(&mut self, connection_id: &i64, id: &TabId) {
        let Some(connection) = self.get_mutable_connection(connection_id) else {
            return;
        };
        let Some(index) = connection.tabs.iter().position(|t| &t.id == id) else {
            return;
        };
        connection.tabs.remove(index);
        if connection.active_tab.as_ref() == Some(id) {
            connection.active_tab = connection
                .tabs
                .get(index)
                .or_else(|| connection.tabs.last())
                .map(|t| t.id.clone());
        }
    }
}

#[derive(Debug)]
pub(crate) struct ConnectionState {
    pub(crate) id: i64,
    pub(crate) driver: ConnectedDriver,
    pub(crate) catalog: Vec<CatalogNode>,
    pub(crate) tabs: Vec<Tab>,
    pub(crate) active_tab: Option<TabId>,
}

impl ConnectionState {
    fn has_tab(&self, id: &TabId) -> bool {
        self.tabs.iter().any(|t| &t.id == id)
    }
}

#[derive(Debug)]
pub(crate) struct Tab {
    pub(crate) id: TabId,
    pub(crate) view: TabView,
}

impl Tab {
    pub(crate) fn new_table_tab(data: TableData, info: &TableInfo) -> Self {
        let id = TabId::table_id(info);
        let view = TabView::Table(TableTab {
            data,
            selected_row: None,
            selected_cell: None,
        });

        Tab { id, view }
    }

    pub(crate) fn title(&self) -> &str {
        match &self.id {
            TabId::Table(name) => name,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum TabId {
    Table(String),
}

impl TabId {
    pub(crate) fn table_id(info: &TableInfo) -> Self {
        TabId::Table(format!("{}.{}", info.schema, info.name))
    }
}

#[derive(Debug)]
pub(crate) enum TabView {
    Table(TableTab),
}

#[derive(Debug)]
pub(crate) struct TableTab {
    pub(crate) data: TableData,
    pub(crate) selected_row: Option<usize>,
    pub(crate) selected_cell: Option<(usize, usize)>, // x, y
}
