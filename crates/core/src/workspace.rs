//! Read-only workspace manifest loading; no initialisation or writes.
use crate::WorkspaceRoots;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Read},
    path::Path,
};

const MAX_MANIFEST_BYTES: u64 = 64 * 1024;

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceManifest {
    pub schema_version: u32,
    pub name: String,
}

impl WorkspaceManifest {
    pub fn parse(source: &str) -> io::Result<Self> {
        if source.len() as u64 > MAX_MANIFEST_BYTES {
            return Err(invalid("Workspace manifest exceeds size limit"));
        }
        let manifest: Self = serde_yaml::from_str(source).map_err(|e| invalid(e.to_string()))?;
        if manifest.schema_version != 1 {
            return Err(invalid("Unsupported workspace schema version"));
        }
        if manifest.name.trim().is_empty()
            || manifest.name.chars().count() > 120
            || manifest.name.chars().any(char::is_control)
        {
            return Err(invalid("Invalid workspace name"));
        }
        Ok(manifest)
    }
}
fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

#[derive(Debug)]
pub struct Workspace {
    pub roots: WorkspaceRoots,
    pub manifest: WorkspaceManifest,
}

impl Workspace {
    pub fn open(source: &Path, output: &Path) -> io::Result<Self> {
        let roots = WorkspaceRoots::open(source, output)?;
        if roots
            .source
            .join(".policyloop-initialising")
            .symlink_metadata()
            .is_ok()
        {
            return Err(invalid(
                "Incomplete workspace initialisation; inspect before recovery",
            ));
        }
        let path = roots.source.join("workspace.yaml");
        let metadata = fs::symlink_metadata(&path)?;
        if !metadata.is_file() || metadata.file_type().is_symlink() {
            return Err(invalid("Workspace manifest must be a regular file"));
        }
        let mut text = String::new();
        fs::File::open(path)?
            .take(MAX_MANIFEST_BYTES + 1)
            .read_to_string(&mut text)?;
        let manifest = WorkspaceManifest::parse(&text)?;
        Ok(Self { roots, manifest })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_schema_and_name() {
        assert_eq!(
            WorkspaceManifest::parse("schema_version: 1\nname: Example clinic\n")
                .unwrap()
                .name,
            "Example clinic"
        );
        for input in [
            "schema_version: 2\nname: Test",
            "schema_version: 1\nname: ' '",
            "schema_version: 1\nname: Test\nextra: true",
            "schema_version: 1\nschema_version: 1\nname: Test",
        ] {
            assert!(WorkspaceManifest::parse(input).is_err(), "{input}");
        }
        assert!(WorkspaceManifest::parse(&"x".repeat(65537)).is_err());
    }
    #[test]
    fn opens_existing_workspace_without_mutation() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        let path = source.join("workspace.yaml");
        let original = "schema_version: 1\nname: Example clinic\n";
        fs::write(&path, original).unwrap();
        assert_eq!(
            Workspace::open(&source, &output).unwrap().manifest.name,
            "Example clinic"
        );
        assert_eq!(fs::read_to_string(path).unwrap(), original);
        assert_eq!(fs::read_dir(output).unwrap().count(), 0);
    }
    #[test]
    fn rejects_unsupported_schemas_and_interrupted_initialisation_without_mutation() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        Workspace::initialise(&source, &output, "Test").unwrap();
        let manifest = source.join("workspace.yaml");
        let original = fs::read(&manifest).unwrap();
        fs::write(source.join("content/policy.md"), "Preserve draft").unwrap();
        fs::write(output.join("policy.pdf"), "Preserve published bytes").unwrap();
        for version in [0, 2, u32::MAX] {
            let text = format!("schema_version: {version}\nname: Test\n");
            fs::write(&manifest, &text).unwrap();
            assert!(Workspace::open(&source, &output).is_err());
            assert_eq!(fs::read_to_string(&manifest).unwrap(), text);
            assert_eq!(
                fs::read_to_string(source.join("content/policy.md")).unwrap(),
                "Preserve draft"
            );
            assert_eq!(
                fs::read_to_string(output.join("policy.pdf")).unwrap(),
                "Preserve published bytes"
            );
            assert_eq!(
                fs::read_dir(source.join(".policyloop/journal"))
                    .unwrap()
                    .count(),
                0
            );
        }
        fs::write(&manifest, &original).unwrap();
        fs::write(source.join(".policyloop-initialising"), "").unwrap();
        assert!(Workspace::open(&source, &output).is_err());
        assert!(source.join(".policyloop-initialising").exists());
        assert_eq!(fs::read(manifest).unwrap(), original);
    }
    #[cfg(unix)]
    #[test]
    fn rejects_symlink_manifest() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        let external = temp.path().join("external.yaml");
        fs::write(&external, "schema_version: 1\nname: Test").unwrap();
        std::os::unix::fs::symlink(external, source.join("workspace.yaml")).unwrap();
        assert!(Workspace::open(&source, &output).is_err());
    }
}

impl Workspace {
    /// Initialise only an existing empty private directory. Never adopt or
    /// overwrite an existing workspace. On partial failure leave created
    /// entries intact for inspection rather than recursively deleting data.
    /// Caller must ensure exclusive access to both roots during this operation.
    pub fn initialise(source: &Path, output: &Path, name: &str) -> io::Result<Self> {
        use std::io::Write;
        let roots = WorkspaceRoots::open(source, output)?;
        let manifest = WorkspaceManifest {
            schema_version: 1,
            name: name.into(),
        };
        let yaml = serde_yaml::to_string(&manifest).map_err(|e| invalid(e.to_string()))?;
        WorkspaceManifest::parse(&yaml)?;
        if fs::read_dir(&roots.source)?.next().transpose()?.is_some() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "Private workspace directory must be empty",
            ));
        }
        // Reserve the initialisation marker exclusively before creating folders.
        let marker = roots.source.join(".policyloop-initialising");
        let reservation = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&marker)?;
        reservation.sync_all()?;
        // Recheck after reservation to detect entries introduced before it.
        for entry in fs::read_dir(&roots.source)? {
            if entry?.file_name() != std::ffi::OsStr::new(".policyloop-initialising") {
                drop(reservation);
                fs::remove_file(&marker)?;
                return Err(io::Error::new(io::ErrorKind::AlreadyExists, "Private workspace directory changed during initialisation"));
            }
        }
        for directory in ["content", "collections", "themes", "layouts", "components", "assets", "automations", "history", "publications", ".policyloop"] {
            fs::create_dir(roots.source.join(directory))?;
        }
        for directory in [
            "publications/manifests",
            "publications/archives",
            ".policyloop/journal",
        ] {
            fs::create_dir(roots.source.join(directory))?;
        }
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(roots.source.join("workspace.yaml"))?;
        file.write_all(yaml.as_bytes())?;
        file.sync_all()?;
        drop(file);
        drop(reservation);
        fs::remove_file(marker)?;
        Ok(Self { roots, manifest })
    }
}

#[cfg(test)]
mod initialisation_tests {
    use super::*;
    #[test]
    fn initialises_empty_private_root_without_touching_output() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        fs::write(output.join("existing.pdf"), b"existing").unwrap();
        Workspace::initialise(&source, &output, "Example").unwrap();
        assert_eq!(
            Workspace::open(&source, &output).unwrap().manifest.name,
            "Example"
        );
        assert!(source.join(".policyloop/journal").is_dir());
        assert!(source.join("publications/archives").is_dir());
        assert!(!source.join(".policyloop-initialising").exists());
        assert_eq!(fs::read(output.join("existing.pdf")).unwrap(), b"existing");
        assert!(Workspace::initialise(&source, &output, "Replacement").is_err());
        assert_eq!(
            Workspace::open(&source, &output).unwrap().manifest.name,
            "Example"
        );
    }
    #[test]
    fn refuses_nonempty_source_and_invalid_name() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        assert!(Workspace::initialise(&source, &output, " ").is_err());
        assert_eq!(fs::read_dir(&source).unwrap().count(), 0);
        fs::write(source.join("existing.md"), b"preserve").unwrap();
        assert!(Workspace::initialise(&source, &output, "Example").is_err());
        assert_eq!(fs::read(source.join("existing.md")).unwrap(), b"preserve");
        assert!(!source.join("workspace.yaml").exists());
    }
}

#[derive(Debug,Serialize,PartialEq,Eq)]
pub struct MigrationPlan{pub from:u32,pub to:u32,pub requires_backup:bool}
/// No speculative migrations: schema 1 is the only supported format.
pub fn plan_migration(from:u32,to:u32)->io::Result<MigrationPlan>{
 if from!=1||to!=1{return Err(invalid("No registered migration for these schema versions"));}
 Ok(MigrationPlan{from,to,requires_backup:false})
}
#[cfg(test)]mod migration_tests{
 use super::*;
 #[test]fn unknown_versions_fail_closed(){
  assert_eq!(plan_migration(1,1).unwrap(),MigrationPlan{from:1,to:1,requires_backup:false});
  for (a,b) in [(0,1),(1,2),(2,1),(2,2)]{assert!(plan_migration(a,b).is_err());}
 }
}
