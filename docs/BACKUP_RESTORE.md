# Backup and restoration administration

PolicyLoop stores authoritative documents and configuration in the private workspace. Keep backups accessible only to authorised policy administrators. Staff output is separate and is not included.

## Create and verify a backup

Close other authoring sessions and ensure synchronisation is settled. Choose a new directory outside both workspace roots, with an existing parent directory.

```powershell
policyloop backup "C:\Policies\Private" "C:\Policies\Staff" "D:\Backups\PolicyLoop-01"
policyloop verify-backup "D:\Backups\PolicyLoop-01"
```

Check the exit code after each command. Do not rely on a partial export. The manifest records SHA-256 hashes and sizes, not cryptographic authenticity. Keep an independent protected copy.

## Restore

```powershell
policyloop restore "D:\Backups\PolicyLoop-01" "C:\Policies\Restored" "C:\Policies\Staff"
policyloop validate "C:\Policies\Restored" "C:\Policies\Staff"
```

The destination must not exist. Preserve the original workspace until the restored documents, assets, history and configuration have been reviewed. Restoration does not republish staff files. An initialisation marker indicates an interrupted restore; do not remove it to force the workspace open.

## Current limitations

The portable directory format excludes runtime locks, indexes and recovery journals. Limits are 10,000 files, 64 MiB per file and 1 GiB total. External applications must not modify source or backup files during operations. Full disaster recovery, Windows installer availability and scheduled backup acceptance are pending. Test restoration independently before relying on this workflow.
