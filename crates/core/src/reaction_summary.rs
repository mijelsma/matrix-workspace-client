#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReactionSummary {
    pub key: String,
    pub count: usize,
    pub selected: bool,
}
