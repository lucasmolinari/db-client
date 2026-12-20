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

// TODO: properly think about the data structure we use here.
#[derive(Debug, Clone)]
pub struct TableData {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Option<String>>>, // outer vec is rows and inner is the cells
}

#[derive(Debug)]
pub enum CatalogNode {
    Branch {
        name: String,
        children: Vec<CatalogNode>,
    },
    Table(TableInfo),
}
