# AARVAK Windows release channel

## Using the launcher

Use [Start AARVAK.cmd](../Start%20AARVAK.cmd) from the trusted checkout with the app closed. It checks for an update before opening the app. Opening the old executable directly bypasses the launcher. Running sessions are never forcibly closed. For a disconnected launch run `python -B tools/aarvak_launcher.py --offline`.

The initial installation must already have a working desktop, a worker and a Galaxy database. Use the designated Windows account with Python 3.12, WebView2, the existing AARVAK Node and PostgreSQL installations and GitHub CLI signed into github.com with read access to repository contents and Actions artifacts. The launcher uses the stored CLI login. It does not request a token in chat.

## Publishing

Use a pull request for master. The owner's merge is the single human approval on GitHub. No additional reviewer is required. The launcher checks for active rules requiring pull requests and blocking force pushes and deletion whenever it reads the release head. If the rules cannot be verified, automatic adoption stops. Current rules alone cannot establish historical review. Reassess merge permissions before granting another account write access.

1. A developer or Bernard prepares an isolated change. Review its diff, data handling, tests and release impact. Get owner approval before publishing and merging. Only sanitised content belongs on the public repository. Never publish the current local history as a shortcut.
2. Merge the approved change into master under the repository owner's account. The [Windows workflow](../.github/workflows/windows-master.yml) tests and packages an artifact with the exact revision. It has read-only repository permissions. A successful run does not prove human review. Keep review and branch protection independent of the build.
3. On the next managed start, the launcher checks the current master revision, repository, push actor, workflow source against the trusted local copy, successful run, artifact metadata and digests. Builds triggered by a different account are ineligible for automatic adoption. An updated workflow needs a separate trusted local review. Expired artifacts require a fresh build.
4. The launcher installs into a separate slot under the Windows profile. It locks the desktop and each owner database, rejects running or incomplete clusters and compares the complete offline owner trees with a readback of a protected backup. It excludes transient chat lock files and UI caches. It checks that the worker contains the packaged schema and requires the previous schema to match. Schema changes need a separately reviewed migration and recovery plan.
5. A disposable database verifies all four Galaxies, isolation and restart. The launcher checks the data fingerprints again immediately before and after the slot switch. A failed or interrupted switch leaves the previous slot authoritative. A failed check does not certify the candidate. No cloud messages are sent by this probe.

## Recovery

Close the app and use [Recover AARVAK.cmd](../Recover%20AARVAK.cmd) to switch to the previous code and pause updates. The launcher backs up current data again. The first rollback checks the original executable, worker and adapter against their saved fingerprints. Later rollbacks verify the previous managed slot. No rollback restores an old database over newer messages. To re-enable checks after reviewing the failure use `python -B tools/aarvak_launcher.py --resume`.

Backups remain under the account's local AARVAK Releases directory with owner, administrator and SYSTEM permissions. They contain sensitive database files and rely on the existing Windows account keys. Keep them out of Git. These copies do not replace encrypted off-machine backups or recovery keys. No automatic pruning runs.

## Limits

The trusted launcher and workflow pin live outside the replaceable application. Keep that checkout protected. The checks cover data during the switch and synthetic worker behaviour. They do not prove the installed UI can start, restore actual owner data, or prevent a defect writing bad data later. If data appears damaged, close the application and retain the backup for separate recovery. No live installation or publication is part of the synthetic verification.
