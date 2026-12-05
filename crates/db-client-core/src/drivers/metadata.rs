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
