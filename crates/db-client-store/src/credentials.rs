pub(crate) struct CredentialStore;

impl CredentialStore {
    pub(crate) fn set_password(id: i64, password: &str) -> Result<(), keyring::Error> {
    }
}
