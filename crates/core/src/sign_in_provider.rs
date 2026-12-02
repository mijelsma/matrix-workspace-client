#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SignInProvider {
    id: String,
    name: String,
}

impl SignInProvider {
    pub fn new(id: String, name: String) -> Self {
        Self {
            id,
            name: safe_display_name(&name),
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

fn safe_display_name(name: &str) -> String {
    let bounded = name
        .chars()
        .filter(|character| !character.is_control())
        .take(80)
        .collect::<String>();
    let bounded = bounded.trim();
    if bounded.is_empty() {
        "Single sign-on".to_owned()
    } else {
        bounded.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_provider_names_safe_and_bounded_for_display() {
        let provider = SignInProvider::new(
            "provider-id".into(),
            format!("  Git\nLab {}", "x".repeat(100)),
        );

        assert!(!provider.name().contains('\n'));
        assert!(provider.name().chars().count() <= 80);
        assert!(!provider.name().starts_with(' '));
    }

    #[test]
    fn gives_empty_provider_names_an_honest_fallback() {
        let provider = SignInProvider::new("provider-id".into(), "\n\t".into());

        assert_eq!(provider.name(), "Single sign-on");
    }
}
