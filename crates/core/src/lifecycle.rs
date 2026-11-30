//! Pure lifecycle rules. No approval or publication side effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum State {
    Draft,
    InReview,
    Approved,
    Published,
    Superseded,
    Withdrawn,
}
impl State {
    pub fn permits(self, next: Self) -> bool {
        use State::*;
        matches!(
            (self, next),
            (Draft, InReview)
                | (InReview, Draft)
                | (InReview, Approved)
                | (Approved, Published)
                | (Published, Superseded)
                | (Published, Withdrawn)
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_bypassing_review() {
        assert!(!State::Draft.permits(State::Published));
        assert!(!State::Approved.permits(State::Draft));
        assert!(State::InReview.permits(State::Approved));
        assert!(State::Published.permits(State::Superseded));
    }
}
