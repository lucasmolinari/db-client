use crate::domain::ConnectionForm;

pub(crate) enum AppModal {
    Connection(ConnectionForm),
    CloseConnection(i64),
}
