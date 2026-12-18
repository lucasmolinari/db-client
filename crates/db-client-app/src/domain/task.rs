#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
pub(crate) enum Task {
    TestConnection,
    Connect(i64),
    LoadCatalog(i64),
}
