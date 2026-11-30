//! Bounded line comparison with local alignment.
#[derive(Debug, PartialEq, serde::Serialize)]
pub struct Change {
    pub line: usize,
    pub before: Option<String>,
    pub after: Option<String>,
}

pub fn compare(before: &str, after: &str) -> Result<Vec<Change>, String> {
    if before.len().saturating_add(after.len()) > 8 * 1024 * 1024 {
        return Err("Comparison too large".into());
    }
    let a: Vec<_> = before.split_inclusive('\n').collect();
    let b: Vec<_> = after.split_inclusive('\n').collect();
    let (mut i, mut j) = (0, 0);
    let mut changes = Vec::new();
    const LOOKAHEAD: usize = 32;
    while i < a.len() || j < b.len() {
        if a.get(i) == b.get(j) {
            i += 1;
            j += 1;
            continue;
        }
        if changes.len() >= 10000 {
            return Err("Too many changed lines".into());
        }
        let insertion = a.get(i).and_then(|line| {
            b.iter().skip(j + 1).take(LOOKAHEAD).position(|candidate| candidate == line)
        });
        let deletion = b.get(j).and_then(|line| {
            a.iter().skip(i + 1).take(LOOKAHEAD).position(|candidate| candidate == line)
        });
        let insert = i == a.len() || insertion.is_some_and(|n| deletion.is_none_or(|d| n < d));
        let delete = j == b.len() || (!insert && deletion.is_some());
        changes.push(Change {
            line: j + 1,
            before: if insert { None } else { a.get(i).map(|s| (*s).to_owned()) },
            after: if delete { None } else { b.get(j).map(|s| (*s).to_owned()) },
        });
        if !insert { i += 1; }
        if !delete { j += 1; }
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
        assert_eq!(compare("a", "a\n").unwrap().len(), 1);
    }
    #[test]
    fn aligns_insertions_and_deletions() {
        let c = compare("a\nb\nc\n", "a\nx\nb\nc\n").unwrap();
        assert_eq!(c, vec![Change { line: 2, before: None, after: Some("x\n".into()) }]);
        let c = compare("a\nx\nb\nc\n", "a\nb\nc\n").unwrap();
        assert_eq!(c, vec![Change { line: 2, before: Some("x\n".into()), after: None }]);
    }
}
