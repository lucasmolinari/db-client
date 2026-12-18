#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableKind {
    Table,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableInfo {
    pub schema: String,
    pub name: String,
    pub kind: TableKind,
}

#[derive(Debug)]
pub enum CatalogNode {
    Branch {
        name: String,
        children: Vec<CatalogNode>,
    },
    Table(TableInfo),
}
