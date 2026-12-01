//! Private register export; spreadsheet formula prefixes are neutralised.
use crate::library::Entry;
fn cell(s: &str) -> String {
    let prefix =
        if s.trim_start().starts_with(['=', '+', '-', '@']) || s.starts_with(['\t', '\r', '\n']) {
            "'"
        } else {
            ""
        };
    format!("\"{}{}\"", prefix, s.replace('"', "\"\""))
}
pub fn csv(entries: &[Entry]) -> String {
    let mut out = String::from("ID,Title,Path,Duplicate ID\r\n");
    for e in entries {
        out.push_str(&format!(
            "{},{},{},{}\r\n",
            cell(e.id.as_deref().unwrap_or("")),
            cell(&e.title),
            cell(&e.path.to_string_lossy()),
            e.duplicate_id
        ));
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escapes_cells() {
        assert_eq!(cell("a,\"b"), "\"a,\"\"b\"");
        assert_eq!(cell("=1+1"), "\"'=1+1\"");
    }
}
