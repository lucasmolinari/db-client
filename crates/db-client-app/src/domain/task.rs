#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
pub(crate) enum Task {
    TestConnection,
    LoadConnections,
    Connect(i64),
    LoadCatalog(i64),
    LoadTable(i64),
}
