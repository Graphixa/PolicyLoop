//! Bounded line comparison; no quadratic allocation.
#[derive(Debug, PartialEq, serde::Serialize)]
pub struct Change {
    pub line: usize,
    pub before: Option<String>,
    pub after: Option<String>,
}
pub fn compare(before: &str, after: &str) -> Result<Vec<Change>, String> {
    if before.len() + after.len() > 8 * 1024 * 1024 {
        return Err("Comparison too large".into());
    }
    let mut a = before.split_inclusive('\n');
    let mut b = after.split_inclusive('\n');
    let mut changes = Vec::new();
    let mut line = 1;
    loop {
        let old = a.next();
        let new = b.next();
        if old.is_none() && new.is_none() {
            break;
        }
        if old != new {
            if changes.len() >= 10000 {
                return Err("Too many changed lines".into());
            }
            changes.push(Change {
                line,
                before: old.map(str::to_owned),
                after: new.map(str::to_owned),
            });
        }
        line += 1;
    }
    Ok(changes)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reports_changed_and_added_lines() {
        let c = compare("a\nb\n", "a\nc\nd\n").unwrap();
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].line, 2);
        assert_eq!(c[1].before, None);
        assert!(compare("a", "a\n").unwrap().len() == 1);
    }
}
