# Local review reminder scheduling

PolicyLoop does not run an always-on service. Windows Task Scheduler can invoke the installed CLI when available. Reports currently describe working documents, not approved revisions.

Create a task under the authorised policy author's account, using a daily trigger and the PowerShell executable as the action. Use a private report directory outside the staff output root. Save the following as a local script, adjusting paths to your installation:

```powershell
$date = Get-Date -Format yyyy-MM-dd
$report = & 'C:\PolicyLoop\policyloop.exe' reminders 'C:\Policies\Private' 'C:\Policies\Staff' $date
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$report | Set-Content -LiteralPath 'C:\PrivateReports\review-reminders.json' -Encoding UTF8
```

Configure the task to run the script with `-NoProfile -File` and its full path. Do not bypass execution policy or elevate privileges. Prevent overlapping task instances. A busy workspace may reject the cooperative lock; inspect task history and retry later. Keep reports private and restrict access to authorised staff. Test manually before enabling the schedule. No email delivery is implied. Installation and scheduled execution acceptance remain unverified.
