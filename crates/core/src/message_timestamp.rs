#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MessageTimestamp {
    full: String,
    compact: Option<String>,
}

impl MessageTimestamp {
    pub fn new(full: String, compact: String) -> Self {
        Self {
            full,
            compact: Some(compact),
        }
    }

    pub fn full(&self) -> &str {
        &self.full
    }

    pub fn compact(&self) -> &str {
        self.compact.as_deref().unwrap_or(&self.full)
    }
}

impl From<String> for MessageTimestamp {
    fn from(full: String) -> Self {
        Self {
            full,
            compact: None,
        }
    }
}

impl From<&str> for MessageTimestamp {
    fn from(full: &str) -> Self {
        Self::from(full.to_owned())
    }
}
