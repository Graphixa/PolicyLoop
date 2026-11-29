//! Preliminary declarative collection schema.
use serde::{Deserialize, Serialize};
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Collection {
    pub schema_version: u32,
    pub name: String,
    pub required_metadata: Vec<String>,
    pub review_interval_months: u16,
}
impl Collection {
    pub fn parse(yaml: &str) -> Result<Self, String> {
        if yaml.len() > 65536 { return Err("Collection exceeds size limit".into()); }
        let value: Self = serde_yaml::from_str(yaml).map_err(|e| e.to_string())?;
        if value.schema_version != 1 || value.name.trim().is_empty() || !(1..=120).contains(&value.review_interval_months) { return Err("Invalid collection configuration".into()); }
        let mut seen = std::collections::HashSet::new();
        for field in &value.required_metadata {
            if field.is_empty() || !field.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') || !seen.insert(field) { return Err("Invalid or duplicate metadata field".into()); }
        }
        Ok(value)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_collection() {
        let valid = "schema_version: 1\nname: Policies\nrequired_metadata: [id, title, owner]\nreview_interval_months: 12";
        assert!(Collection::parse(valid).is_ok());
        assert!(Collection::parse(&valid.replace("id, title, owner", "id, id")).is_err());
        assert!(Collection::parse(&valid.replace("months: 12", "months: 0")).is_err());
    }
}
