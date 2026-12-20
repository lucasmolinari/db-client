#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TableKind {
    Table,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TableInfo {
    pub schema: String,
    pub name: String,
    pub kind: TableKind,
}

#[derive(Debug, Clone)]
pub struct TableData {
    pub columns: Vec<TableColumn>,
    pub rows: Vec<TableRow>,
}

#[derive(Debug, Clone)]
pub struct TableColumn {
    pub name: String,
    pub data_type: Option<String>,
    pub primary_key: bool,
    pub foreign_keys: Vec<ForeignKey>,
}

#[derive(Debug, Clone)]
pub struct ForeignKey {
    pub schema: Option<String>,
    pub table: String,
    pub column: String,
}

#[derive(Debug, Clone)]
pub struct TableRow {
    pub cells: Vec<Cell>,
}

#[derive(Debug, Clone)]
pub enum Cell {
    Null,
    Text(String),
}

#[derive(Debug)]
pub enum CatalogNode {
    Branch {
        name: String,
        children: Vec<CatalogNode>,
    },
    Table(TableInfo),
}
