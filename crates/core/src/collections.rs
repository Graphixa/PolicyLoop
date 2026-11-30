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
        if yaml.len() > 65536 {
            return Err("Collection exceeds size limit".into());
        }
        let value: Self = serde_yaml::from_str(yaml).map_err(|e| e.to_string())?;
        if value.schema_version != 1
            || value.name.trim().is_empty()
            || !(1..=120).contains(&value.review_interval_months)
        {
            return Err("Invalid collection configuration".into());
        }
        let mut seen = std::collections::HashSet::new();
        for field in &value.required_metadata {
            if field.is_empty()
                || !field.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                || !seen.insert(field)
            {
                return Err("Invalid or duplicate metadata field".into());
            }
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

impl Collection {
    pub fn validate_document(&self, source: &str) -> Result<(), String> {
        for field in &self.required_metadata {
            if crate::library::metadata_field(source, field)
                .is_none_or(|value| value.trim().is_empty())
            {
                return Err(format!("Missing or invalid metadata: {field}"));
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod metadata_tests {
    use super::*;
    #[test]
    fn requires_nonempty_string_fields() {
        let schema = Collection::parse("schema_version: 1\nname: Policies\nrequired_metadata: [id, title]\nreview_interval_months: 12").unwrap();
        assert!(schema
            .validate_document("---\nid: P001\ntitle: Policy\n---\nBody")
            .is_ok());
        assert!(schema.validate_document("---\nid: P001\n---").is_err());
    }
}

use crate::{documents::DocumentSnapshot, library::metadata_field, locking::WriterGuard};
use std::{
    fs,
    io::{self, Read},
    path::Path,
};
impl WriterGuard {
    pub fn validate_managed_document(
        &self,
        path: &Path,
        source: &str,
        replacing: bool,
    ) -> io::Result<()> {
        let invalid = |message: String| io::Error::new(io::ErrorKind::InvalidInput, message);
        let required = |field: &str| {
            metadata_field(source, field)
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| invalid(format!("Missing metadata: {field}")))
        };
        let id = required("id")?;
        required("title")?;
        let collection = required("collection")?;
        crate::paths::validate_component(&collection)?;
        if collection.len() > 80
            || !collection
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err(invalid("Invalid collection identifier".into()));
        }
        let directory = self.source.join("collections");
        let meta = fs::symlink_metadata(&directory)?;
        if !meta.is_dir() || meta.file_type().is_symlink() {
            return Err(invalid("Invalid collection directory".into()));
        }
        let config = directory.join(format!("{collection}.yaml"));
        let meta = fs::symlink_metadata(&config)?;
        if !meta.is_file()
            || meta.file_type().is_symlink()
            || !fs::canonicalize(&config)?.starts_with(&directory)
        {
            return Err(invalid("Invalid collection configuration path".into()));
        }
        let mut yaml = String::new();
        fs::File::open(config)?
            .take(65537)
            .read_to_string(&mut yaml)?;
        Collection::parse(&yaml)
            .and_then(|schema| schema.validate_document(source))
            .map_err(invalid)?;
        if replacing {
            let previous = self.read_document(path)?;
            if let Some(previous_id) = metadata_field(&previous.text, "id") {
                if previous_id != id {
                    return Err(invalid("Existing document ID cannot change".into()));
                }
            }
        }
        for entry in self.list_documents()? {
            if entry.id.as_deref() == Some(id.as_str()) && !(replacing && entry.path == path) {
                return Err(invalid("Duplicate document ID".into()));
            }
        }
        Ok(())
    }
    pub fn create_managed_document(
        &self,
        path: &Path,
        source: &str,
    ) -> io::Result<DocumentSnapshot> {
        self.validate_managed_document(path, source, false)?;
        self.create_document(path, source)
    }
    pub fn replace_managed_document(
        &self,
        path: &Path,
        expected: [u8; 32],
        source: &str,
    ) -> io::Result<DocumentSnapshot> {
        self.validate_managed_document(path, source, true)?;
        self.replace_document(path, expected, source)
    }
}
#[cfg(test)]
mod managed_tests {
    use super::*;
    use crate::workspace::Workspace;
    #[test]
    fn enforces_collection_and_identity_before_writing() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        let workspace = Workspace::initialise(&source, &output, "Test").unwrap();
        fs::write(source.join("collections/policies.yaml"), "schema_version: 1\nname: Policies\nrequired_metadata: [owner]\nreview_interval_months: 12").unwrap();
        let guard = WriterGuard::acquire(&workspace).unwrap();
        let text = "---\nid: P001\ntitle: Policy\ncollection: policies\nowner: Admin\n---\nBody";
        let first = guard
            .create_managed_document(Path::new("first.md"), text)
            .unwrap();
        assert!(guard
            .create_managed_document(Path::new("second.md"), text)
            .is_err());
        assert!(guard
            .create_managed_document(
                Path::new("second.md"),
                &text.replace("P001", "P002").replace("owner: Admin", "")
            )
            .is_err());
        assert!(guard
            .replace_managed_document(
                Path::new("first.md"),
                first.hash,
                &text.replace("P001", "P003")
            )
            .is_err());
        assert_eq!(
            guard.read_document(Path::new("first.md")).unwrap().text,
            text
        );
        assert!(!source.join("content/second.md").exists());
        assert!(guard
            .replace_managed_document(
                Path::new("first.md"),
                first.hash,
                &text.replace("Body", "Updated")
            )
            .is_ok());
    }
}

#[derive(Serialize)]
pub struct CollectionEntry {
    pub id: String,
    pub schema: Collection,
}
impl WriterGuard {
    fn collection_directory(&self) -> io::Result<std::path::PathBuf> {
        let directory = self.source.join("collections");
        let meta = fs::symlink_metadata(&directory)?;
        if !meta.is_dir()
            || meta.file_type().is_symlink()
            || !fs::canonicalize(&directory)?.starts_with(&self.source)
        {
            return Err(io::Error::other("Invalid collection directory"));
        }
        Ok(directory)
    }
    pub fn list_collections(&self) -> io::Result<Vec<CollectionEntry>> {
        let mut result = Vec::new();
        for (index, entry) in fs::read_dir(self.collection_directory()?)?.enumerate() {
            if index >= 1000 {
                return Err(io::Error::other("Collection limit exceeded"));
            }
            let entry = entry?;
            let path = entry.path();
            if !entry.file_type()?.is_file()
                || path.extension().and_then(|s| s.to_str()) != Some("yaml")
            {
                continue;
            }
            let id = path
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or_else(|| io::Error::other("Invalid collection name"))?
                .to_owned();
            crate::paths::validate_component(&id)?;
            let mut yaml = String::new();
            fs::File::open(path)?
                .take(65537)
                .read_to_string(&mut yaml)?;
            result.push(CollectionEntry {
                id,
                schema: Collection::parse(&yaml).map_err(io::Error::other)?,
            });
        }
        result.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(result)
    }
    pub fn create_collection(&self, id: &str, schema: Collection) -> io::Result<()> {
        use std::io::Write;
        crate::paths::validate_component(id)?;
        if id.is_empty()
            || id.len() > 80
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err(io::Error::other("Invalid collection identifier"));
        }
        let yaml = serde_yaml::to_string(&schema).map_err(io::Error::other)?;
        Collection::parse(&yaml).map_err(io::Error::other)?;
        let directory = self.collection_directory()?;
        let mut file = tempfile::NamedTempFile::new_in(&directory)?;
        file.write_all(yaml.as_bytes())?;
        file.as_file().sync_all()?;
        file.persist_noclobber(directory.join(format!("{id}.yaml")))
            .map_err(|e| e.error)?;
        Ok(())
    }
}
#[cfg(test)]
mod collection_creation_tests {
    use super::*;
    #[test]
    fn creates_and_lists_without_overwriting() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        let workspace = crate::workspace::Workspace::initialise(&source, &output, "Test").unwrap();
        let guard = WriterGuard::acquire(&workspace).unwrap();
        let schema = || Collection {
            schema_version: 1,
            name: "Policies".into(),
            required_metadata: vec!["owner".into()],
            review_interval_months: 12,
        };
        guard.create_collection("policies", schema()).unwrap();
        assert!(guard.create_collection("policies", schema()).is_err());
        assert!(guard.create_collection("../escape", schema()).is_err());
        assert!(guard.create_collection("AUX", schema()).is_err());
        assert_eq!(guard.list_collections().unwrap()[0].id, "policies");
    }
}
