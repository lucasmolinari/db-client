#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct ConnectionPassword(Option<String>);

impl ConnectionPassword {
    pub fn none() -> Self {
        Self(None)
    }

    pub fn new(password: impl Into<String>) -> Self {
        let password = password.into();
        if password.is_empty() {
            Self(None)
        } else {
            Self(Some(password))
        }
    }

    pub fn from_optional(password: Option<String>) -> Self {
        password.map(Self::new).unwrap_or_default()
    }

    pub fn is_set(&self) -> bool {
        self.0.is_some()
    }

    pub fn as_option(&self) -> Option<&str> {
        self.0.as_deref()
    }

    pub fn into_option(self) -> Option<String> {
        self.0
    }
}

impl From<&str> for ConnectionPassword {
    fn from(password: &str) -> Self {
        Self::new(password)
    }
}

impl From<String> for ConnectionPassword {
    fn from(password: String) -> Self {
        Self::new(password)
    }
}

impl From<Option<String>> for ConnectionPassword {
    fn from(password: Option<String>) -> Self {
        Self::from_optional(password)
    }
}

impl From<ConnectionPassword> for Option<String> {
    fn from(password: ConnectionPassword) -> Self {
        password.into_option()
    }
}
