#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
pub(crate) enum Task {
    TestConnection,
    LoadConnections,
    Connect(i64),
    LoadTable(i64),
}
