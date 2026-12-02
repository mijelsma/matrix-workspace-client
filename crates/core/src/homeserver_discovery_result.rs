#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HomeserverDiscoveryResult {
    resolved_homeserver: String,
    supported_versions: Vec<String>,
}

impl HomeserverDiscoveryResult {
    pub fn new(resolved_homeserver: String, supported_versions: Vec<String>) -> Self {
        Self {
            resolved_homeserver,
            supported_versions,
        }
    }

    pub fn resolved_homeserver(&self) -> &str {
        &self.resolved_homeserver
    }

    pub fn supported_versions(&self) -> &[String] {
        &self.supported_versions
    }
}
