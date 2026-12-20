use crate::domain::workspace::TabId;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Task {
    TestConnection,
    LoadConnections,
    Connect(i64),
    LoadTable(i64, TabId),
}
