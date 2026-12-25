# Changelog

!!! info
    This page mirrors the project [`CHANGELOG.md`](https://github.com/Yamato-Security/suzaku/blob/main/CHANGELOG.md). See the [Releases page](https://github.com/Yamato-Security/suzaku/releases) for downloads.

## 3.2.1 [2026/12/26] - Christmas Release

**Other:**

- Updated [sigma-rust to v0.7.5](https://github.com/Yamato-Security/sigma-rust/releases/tag/v0.7.5). It compares literal values without its character-by-character wildcard matcher and searches lists of `contains` values and keywords in one pass. Detection results are unchanged. Rules that compare whole values, like most CloudTrail rules, run at the same speed as before. (#216) (@YamatoSecurity)

## 3.2.0 [2026/12/25] - Christmas Release

**Bug Fixes:**

- Suzaku exited with status 0 when it rejected its options and did nothing, for example for a missing input file or rules directory, so `suzaku ... && next-step` carried on. These cases now exit with status 1. `aws-ct-metrics` and `aws-ct-summary` now also check for an existing output file before the scan instead of after it, like the other commands. (#165) (@and910805)
- A time range that no event can fall into silently produced an empty result. Suzaku now reports an error for a `--time-offset` of zero or less, a `--timeline-start` after `--timeline-end`, and a `--time-offset` that starts after `--timeline-end`. (#165) (@and910805)
- `suzaku` and `suzaku --help` could panic when the reader closed the pipe early, as in `suzaku --help | head -1`. (#165) (@and910805)
- Suzaku now exits with status 1 when the GeoIP directory is missing its databases, the output profile cannot be read, or no rules apply to the selected log source. A missing profile no longer causes `aws-ct-search` to panic. (#210) (@YamatoSecurity)
- Suzaku now reports malformed correlation rules, invalid time windows and missing base rules before scanning. Previously, an invalid rule could leave a scan with zero usable rules and a successful exit status. (#210) (@YamatoSecurity)
- An unreadable single input (`-f`) now exits with status 1. Invalid search filters and regular expressions also fail before opening the output, so these errors preserve previous results even with `--clobber`. Directory scans still skip individual unreadable files. (#210) (@YamatoSecurity)
- `aws-ct-metrics` and `aws-ct-summary` now exit with status 1 if another process creates the requested output during the scan and `--clobber` is off. (#210) (@YamatoSecurity)
- A `--time-offset` that reaches back more than about 262,000 years, such as `300000y`, made Suzaku panic. It now keeps every event. (#210) (@YamatoSecurity)
- Since 3.1.0, the results of `aws-ct-timeline`, `azure-timeline`, `gws-timeline` and `aws-ct-search` started with an extra empty column named `# SPDX-License-Identifier`. Suzaku read the license header at the top of the output profiles as a field. Lines that start with `#` in a profile are now skipped. (#215) (@YamatoSecurity)

**Other:**

- The macOS and Linux binaries now retain their executable permissions when extracted from the release ZIP archives. The combined archive includes one complete checkout of the rules. (#209) (@YamatoSecurity)
- Added regression tests for GeoIP enrichment in `aws-ct-metrics` and `aws-ct-summary`. (#211) (@and910805) (@YamatoSecurity)
- Updated Parquet and Arrow JSON to 60.2.0 and refreshed the other Rust dependencies. The bundled DuckDB engine stays at 1.5.6 because DuckDB 2 does not build for the Linux musl release yet. (#214) (#215) (@YamatoSecurity)

## 3.1.1 [2026/12/12] - Winter Release

**Bug Fixes:**

- Updated [sigma-rust to v0.7.4](https://github.com/Yamato-Security/sigma-rust/releases/tag/v0.7.4). Correlations now use sliding windows. For example, three failed console logins from the same IP at `12:04:58`, `12:04:59` and `12:05:00` now trigger “Many Failed Logins”. Events exactly five minutes apart fall outside a five-minute window.
- Rules with exact counts or upper limits now evaluate the whole burst. Four rapid events no longer trigger a rule that requires exactly three.
- For rules with `generate: true`, overlapping windows can share a base event. Suzaku reports that event once in the timeline and summary while keeping both correlation alerts. (#208) (@YamatoSecurity)

## 3.1.0 [2026/12/12] - Winter Release

**Bug Fixes:**

- Correlation rules ignored their `group-by` fields. sigma-rust v0.7.1 read only the key `group_by`, while the rules spell it `group-by` as the Sigma specification does, so every correlation counted the matching events of all users and source IPs in each time window together. For example, three failed console logins from three different IP addresses fired "Many Failed Logins", reported with all three addresses. Correlations now count per group, such as per source IP and access key. An event without one of the `group-by` fields, such as an anonymous call without `userIdentity.accessKeyId`, is left out of that correlation. Correlation results can differ from earlier versions. (#207) (@YamatoSecurity)
- `temporal_ordered` correlations missed a sequence when a step repeated. A time window was rejected whenever a step matched again after a later one, so `GetCallerIdentity`, `ListBuckets` and another `GetCallerIdentity` from one access key did not fire "S3 Enum After GetCallerIdentity". The steps now only have to occur in order. (#207) (@YamatoSecurity)

**Other:**

- Suzaku is now licensed under the [Reciprocal Public License 1.5 (RPL-1.5)](https://github.com/Yamato-Security/suzaku/blob/main/LICENSE.txt) instead of the GNU AGPLv3. The RPL permits commercial use and requires you to publish the source code of a modified version that you deploy, including for internal business operations. Internal research and personal use are not deployment. Detection rules stay under the Detection Rule License (DRL) 1.1. The release packages now include `LICENSE.txt`. (#207) (@YamatoSecurity)
- Updated sigma-rust from v0.7.1 to v0.7.3, which contains both fixes and adds the `neq` field modifier and the `i`, `m` and `s` sub-modifiers of `re` for rule authors. (#207) (@YamatoSecurity)
- Refreshed `Cargo.lock` for the release: 90 packages moved to their latest versions compatible with the declared MSRV (`rust-version = "1.97.1"`), including `sigma-rust` 0.7.1 → 0.7.3, `clap` 4.6.7 → 4.6.10, `zip` 9.1.2 → 9.9.0, `rustls` 0.23.46 → 0.23.49, `arrow` 58.4.1 → 58.4.2, `parquet` 59.3.2 → 59.3.3, `openssl` 0.10.81 → 0.10.82, and `serde_json`, `chrono` and `regex`. `ureq` stays at 3.5.0: 3.6 replaces its TLS backend `ring` with `aws-lc-rs`, which needs CMake in the musl cross builds and is untested on the 32-bit and ARM Windows release targets. `comfy-table` stays at 7.1.4 because `arrow` 58, used by `duckdb`, requires it. `duckdb` 1.2, `maxminddb` 0.33 and `parquet` 60 need new version requirements in `Cargo.toml`. (#207) (@YamatoSecurity)

## 3.0.0 [2026/10/27] - Vulnpocalypse Release

> **Release highlights:** Suzaku can now analyze Google Workspace Reports API logs thanks to
> [Eric Capuano](https://github.com/ecapuano) (`@ecapuano`, #194), and AWS CloudTrail Event History
> CSV files downloaded from the AWS Management Console thanks to
> [Fukusuke Takahashi](https://github.com/fukusuket) (`@fukusuket`, #204). Console CSV is a
> convenient but lossy summary format; read the documented limitations before relying on it for
> complete detection coverage.

**New Features:**

- New: the AWS commands (`aws-ct-timeline`, `aws-ct-summary`, `aws-ct-metrics`, `aws-ct-search`) read CloudTrail event history downloaded as CSV from the AWS Management Console. Each row is rebuilt as a CloudTrail record (`Event name` → `eventName`, `User name` → `userIdentity.userName`, `Resources` → `resources[]`, `Read-only` → boolean `readOnly`, ...), so rules and the summary/metrics commands use the same field names as with JSON input. Empty cells become absent fields, so the rules testing `errorCode|exists` tell failed calls from successful ones (an empty string would make the rules looking for failures match every call and those looking for successes match none); `root` gets `userIdentity.type: Root` so root-activity rules still match; and `aws-ct-summary` groups events by `userIdentity.userName` when there is no ARN. This fallback also applies to JSON input: events without an ARN, such as a failed `ConsoleLogin` for a non-existent user (`userName: HIDDEN_DUE_TO_SECURITY_REASONS`), were silently left out before and now appear in the summary under their user name. The CSV is a summary of each event, so some information is not available:
  - It has no `userIdentity.arn`/`type`/`accountId`/`principalId`, `errorMessage`, `requestParameters`, `responseElements` or `additionalEventData`. Rules on those fields (about 22 of the 796 CloudTrail rules, including the console-login rules such as failed logins and logins without MFA) cannot match, and the `UserARN`, `UserAccountID`, `UserPrincipalID` and `ErrorMessage` timeline columns are empty (`UserType` too, except for root).
  - `aws-ct-summary` groups by user name, and for a role that is the session name, so different roles using the same session name are counted as one principal. Rows with no user name (such as calls AWS services make on a user's behalf) are left out, so counts can differ from a JSON export of the same period. The column keeps its `UserARN` name, and the command prints a note with the number of events summarized by name.
  - The console downloads one region at a time. Also download `us-east-1`, where console sign-ins and IAM events are recorded.

  A CSV that is not a console CloudTrail download is rejected with a warning instead of being read as rows no rule can match. Rows with a wrong number of fields (usually broken quoting) or without an `Event time` are skipped, and these and other row problems are recorded with their line numbers in the error log. (#204) (@fukusuket)

- New: `gws-timeline` command for Google Workspace Reports API logs. Reads Admin SDK Reports API `activities.list` output (`.json`/`.jsonl`/`.json.gz`, bare activities, arrays, or `activities.list` pages), splits each activity's `events[]` into one record per sub-event, folds `parameters[]` into top-level fields (with lowercase aliases for `UPPER_CASE` parameter names, e.g. `NEW_VALUE` → `new_value`), and matches rules declaring `service: google_workspace` or `service: google_workspace.<app>` — SigmaHQ's `gworkspace` rules as well as Suzaku's own `suzaku/gws` rules. Ships with `config/gws_profile.yaml`. (#194) (@ecapuano)

- New: `-s, --sort` for `aws-ct-timeline`, `azure-timeline` and `gws-timeline` writes the screen, CSV, JSON and JSONL results in time order instead of the order the log files happened to be scanned in. Rows are ordered by the event time as an instant (so `-l` and mixed `Z`/`+09:00` offsets sort correctly), rows without a parseable time go last, and ties are broken by row content, so the same detection results and output settings produce the same detection-row order regardless of file scan order. This guarantee excludes complete terminal output and DuckDB file bytes; equal-timestamp input order can still affect `temporal_ordered` correlation matches. Results are held in memory until the end of the run: about 1.3 KB per result, 3 KB with `--raw-output`. On 1.9 million CloudTrail detections that added 2.4 GB (5.5 GB with `--raw-output`) to the peak memory and 1-2 seconds to a 70-second run. DuckDB's sorting is unaffected by `-s`; a DuckDB-only run keeps no extra copy. The correlation timestamp fix below also applies to DuckDB. (#195) (@fukusuket)

**Enhancements:**

- `aws-ct-timeline`'s default output profile (`config/aws_profile.yaml`) now orders its columns like the Azure and Google Workspace profiles: `Timestamp, RuleTitle, Level`, then service, action, result, who and where (`EventSource, EventName, ErrorCode, UserName, UserType, SrcIP`), then the remaining details, ending with `RuleAuthor, Tags, RuleID`. `RuleAuthor` was the third column, which pushed `Level`, `UserName` and `SrcIP` off narrow screens such as laptops. Tools that read the CSV output by column position rather than by header name need updating. (#196) (@fukusuket)

- `aws-ct-summary`'s `-s, --include-sts-keys` no longer filters events. Without `-s`, events made with a temporary STS access key (`ASIA...`) used to be left out of the summary entirely, which hid most activity done through AssumeRole, SSO, console sessions and EC2/Lambda roles, including activity by compromised roles. These events are now always summarized, and `-s` only controls whether `ASIA...` keys are listed in `UserAccessKeyIDs` (`user_access_key_ids` in JSON), the same way `aws-ct-metrics` already applies the flag. The output columns are unchanged, but without `-s` the summary now shows more principals and higher counts than earlier versions. In both `aws-ct-summary` and `aws-ct-metrics`, `-s` moves from the `Filtering` to the `Output` help section, and its help text now says what it controls. (#202) (@fukusuket)

**Bug Fixes:**

- With `-f`, a file that could not be read as a log (an unsupported CSV, a JSON or gz file without read permission, an unreadable Parquet file, an unsupported extension) produced an empty result with no message: `aws-ct-summary` and `aws-ct-search` ignored the error, `aws-ct-metrics` exited silently, and the timeline commands still recorded the file as scanned in the DuckDB `suzaku_meta.scanned_files`. All of them now print the reason in red as well as writing it to the error log, and the failed file is not counted as scanned. With `-d`, the number of files skipped because they could not be read is now printed after the scan (the reasons stay in the error log). The `-d`/`-f` help also lists every supported input format (`jsonl` and `csv` were missing). (#204) (@fukusuket)

- The results summary could print differently on identical runs. The "Top alerts" tables and the rule-author table sorted by count only, so equal counts — and which of them made the top 5 — came out in `HashMap` order, and "Dates with most total detections" picked an arbitrary date among equal counts. Equal counts are now ordered by rule title / author name, and the earliest date wins a tie. (#195) (@fukusuket)
- A correlation result's `Timestamp` column and the date it was counted under in the summary were taken from whichever member event the scan reached last, which depends on file scan order, so the same logs could report different times and per-day counts between runs. With Azure and Google Workspace output profiles, whose `Timestamp` field is not `.eventTime`, the column instead showed every member's time joined with ` ¦ `. Both now use one representative time, the latest member event, rendered from the instant (fractional seconds kept; local time with offset under `-l`). Summary dates remain UTC even under `-l`. Correlation timestamps and per-day counts can therefore differ from earlier versions. (#195) (@fukusuket)
- A run in which only correlation rules fired reported `Results saved: None` and deleted the output files it had just written. `write_correlation_record` never set the `has_written` flag that tells `flush_all` the run produced results, so every correlation-only run threw its own output away. (#194) (@ecapuano)
- `--timeline-start`/`--timeline-end` and `--time-offset` dropped every event for an output profile whose `Timestamp` spec is a nested path (`.id.time`), because the time filter looked the key up only as a flat field name. Nested specs now resolve; flat keys are unchanged. (#194) (@ecapuano)

**Other:**

- Refreshed `Cargo.lock` to the newest compatible direct and transitive dependencies, including DuckDB 1.10506.1, Parquet and Arrow JSON 59.3.2, Clap 4.6.7, Ureq 3.5.0, Serde JSON 1.0.154, Regex 1.13.1, Rayon 1.12.0, and their runtime/security dependencies. DuckDB 1.20000 is excluded because its bundled backend does not link on Linux AArch64. The updated graph passes the complete all-target test suite. (@YamatoSecurity)
- Updated MkDocs Material to 9.8.0 to address CVE-2026-73295. (#200) (@Shirofune-Security)
- Updated GitHub Actions and pinned every action used by the documentation workflow to a full commit SHA. (#201) (@Shirofune-Security)
- Added a dedicated `aws-ct-search` command reference to the documentation site. (#197) (@fukusuket)

## 2.0.1 [2026/08/24] - El Niño Release

**Bug Fixes:**

- `--raw-output` silently omitted `SrcASN`, `SrcCity`, and `SrcCountry` even when `-G, --geo-ip` had enriched a matched timeline event. Raw terminal, JSON, and JSONL output now use one profile-derived enrichment path, preserving the original event fields and Sigma metadata while adding the GeoIP fields. (#184) (@vitorparras)
- Event timestamps were looked up by passing the output profile's field spec to `Event::get` verbatim, but those specs are dot-prefixed and may be `|`-separated fallback lists (`.eventTime`, `.time|.eventTimestamp|.CreationTime`) while `Event::get` expects a bare field name, so every lookup returned `None`. As a result the summary's `Dates with most total detections` printed `n/a`, `first_event_time`/`last_event_time` were never set, and **Sigma correlation rules never fired at all** (all five shipped rules were dead). All three call sites now resolve the field through one shared helper using the same "first candidate present wins" rule as the `Timestamp` column, so displayed and analysed timestamps always agree.  (#191) (@fukusuket)

**Other:**

- Refreshed `Cargo.lock` for the release: 59 packages moved to their latest versions compatible with the declared MSRV (`rust-version = "1.97.1"`), including `arrow`/`parquet` 59.1 → 59.2, `clap` 4.6.5 → 4.6.6, `maxminddb` 0.30.0 → 0.30.3, `duckdb` 1.10504 → 1.10505, `libgit2-sys` 1.9.6 → 1.9.7 and `regex`, `serde_json`, `tempfile`, `rayon` and the `icu_*` family. No declared version requirement in `Cargo.toml` changed, so every update is within the floors set in #189. `comfy-table` 8.0.0 was left alone deliberately: it reworks the table API (the `modifiers` module and `load_preset` are gone, `TableStyle` changed shape), which is a code migration touching every table Suzaku renders rather than a version bump, and does not belong in a patch release. (@YamatoSecurity)

## 2.0.0 [2026/07/31] - Black Hat Arsenal USA 2026 Release

**New Features:**

- Added the `azure-timeline` command to create a DFIR timeline for Azure logs. (#109) (@fukusuket)
- New `aws-ct-search` command to search through CloudTrail logs. (#117) (@fukusuket)
- Added support for an ignore-list file (`config/aws_ignore_rule_list.txt`) to skip loading rules by UUID, so superseded/duplicate rules can stay in the repo without being loaded. (#136) (@YamatoSecurity)
- Added Parquet (`.parquet`) input support to the AWS commands (`aws-ct-timeline`, `aws-ct-metrics`, `aws-ct-summary`, `aws-ct-search`) for both `-f` and `-d`. Each row is converted to one JSON event: nested struct columns become nested objects, the known CloudTrail envelope fields (`userIdentity`, `requestParameters`, `responseElements`, …) stored as serialized JSON strings — the shape Athena CTAS / Glue / Firehose pipelines produce — are parsed back into objects so rules can match nested values, and timezone-less `eventTime` TIMESTAMP columns are marked as UTC so time filtering and summaries keep working. Snappy, gzip, zstd, and lz4 compression are supported. (@nishikawaakira)

**Enhancements:**

- Replaced the wildcard (`"*"`) version requirements on ten dependencies with explicit floors, so a future breaking release is a deliberate bump rather than something a `cargo update` accepts silently. Six of them are pre-1.0, where every minor is a breaking change under Cargo's semver rules. This is the failure mode behind #131, where a wildcard-pinned `cidr-utils` shipped a backend that stopped accepting abbreviated CIDR and `--geo-ip` began panicking at startup with nothing in Suzaku having changed. No resolved version changes: `cargo update` produces an identical `Cargo.lock` with and without the floors. (#189) (@YamatoSecurity)
- Errors that end the run are now all printed in red and all honor `--no-color`. Previously the color was inconsistent: some (a nonexistent input path, an invalid `-m, --min-level`, a missing rules folder or output profile, an existing output file without `-C`, a failed `update-rules`) were printed in the default terminal color, and a few others were hard-coded red that ignored `--no-color`. They now share a single `error_msg()` helper with `fatal_error()`. (@fukusuket)
- Warnings and errors raised while processing logs (skipped files, a failed directory scan, correlation-event errors, a missing abused-AWS-API list) are now written to `logs/errorlog-<YYYYMMDD_HHMMSS>.log` instead of the terminal, so they no longer interleave with the progress bar or bury the results summary. The file is created only when there is something to report, its first line is the command line that produced it, and the run ends with a single `Warnings and errors: <n> messages saved to <path>` pointer. Fatal errors that abort the run are still printed to the terminal as well. (@fukusuket)
- Reworked `-t, --output-type` for `aws-ct-summary` to take format **names** like the timeline commands, and added **DuckDB** output. Pass `csv`, `json`, `jsonl`, and/or `duckdb` (comma-separated or repeated), e.g. `-t csv,duckdb`. Because the CSV folds each principal's API calls and attributes into multi-line cells that cannot be queried, the DuckDB output stores them **relationally** across three tables — `summary` (one row per principal), `summary_api_calls` (one row per principal/API, labelled `abused_success`/`abused_failed`/`other_success`/`other_failed`) and `summary_attributes` (one row per principal/value, labelled `aws_region`/`src_ip`/`access_key_id`/`user_agent`) — so questions the CSV cannot answer, such as which source IPs were used by the principals that called an abused API, become ordinary joins. (Breaking: the numeric `-t 1..5` form is replaced by names, matching the other commands.) (@YamatoSecurity)
- Reworked `-t, --output-type` for `aws-ct-timeline` and `azure-timeline` to take format **names** instead of numbers, and added **DuckDB** output. Pass `csv`, `json`, `jsonl`, and/or `duckdb` (comma-separated or repeated) to write any combination at once, e.g. `-t csv,duckdb`; DuckDB output is a self-contained `.duckdb` database with a `timeline` table whose columns are the output-profile fields. (Breaking: the numeric `-t 1..5` form is replaced by names; `aws-ct-search` shares the option and gains the same named formats.) (@YamatoSecurity)
- Added a `Tags` column to the `aws-ct-timeline` and `azure-timeline` output that renders a rule's Sigma `tags` list as a single ` ¦ `-separated string (like Hayabusa) instead of dropping the list. ATT&CK tactics are abbreviated using the editable `config/mitre_tactics.txt` table shared with Hayabusa (e.g. `attack.credential-access` becomes `CredAccess`), while techniques and groups are shortened (`attack.t1562.001` becomes `T1562.001`, `attack.g0035` becomes `G0035`); both the hyphen and underscore tactic spellings are handled. JSON output keeps the value as a flat string. (#62) (@YamatoSecurity)
- Added a `-l, --localtime` option to the `aws-ct-timeline` and `azure-timeline` commands that outputs event timestamps in the machine's local timezone with an explicit UTC offset (e.g. `2023-07-10 12:27:45` becomes `2023-07-10 21:27:45+09:00` in JST) instead of UTC. Unparseable timestamps fall back to the existing UTC rendering. (#34) (@YamatoSecurity)
- Bumped `sigma-rust` to the released `v0.7.1` and updated all other dependencies to their latest versions. `sigma-rust` v0.7.1 keeps the Sigma correlation support suzaku relies on while moving its YAML backend off the deprecated `serde_yml`/`noyalib` (which parsed large unsigned 64-bit values in rules/events as lossy floats) to the actively maintained `yaml_serde`, restoring correct `u64` parsing. (@YamatoSecurity)
- Code refactored for easier handling of different log sources. (@fukusuket)
- Added support for Microsoft Graph API JSON format for Azure logs. (#113) (@fukusuket)
- `azure-timeline` now unwraps the `{ "records": [...] }` batch envelope used by Azure Monitor diagnostic-settings blobs and Event Hub messages (both whole-file and per-line), so those exports are read record-by-record instead of as a single event, and it now loads/matches the `identity_protection` (`riskdetection`) and `privileged_identity_management` (`pim`) rule types, which were previously dropped at load. (#130) (@YamatoSecurity)
- `azure-timeline` now loads and matches SigmaHQ's Microsoft 365 rules, which declare `logsource.service` as `audit`/`exchange`/`threat_detection`/`threat_management` — only `m365` was recognized before, so every upstream m365 rule was dropped at load. These services are routed through the same `Workload`/`RecordType` Unified Audit Log discriminator. (#137) (@YamatoSecurity)
- Added support for the M365 Unified Audit Log to `azure-timeline`: reads `Search-UnifiedAuditLog` CSV exports (and JSON) by unwrapping the `AuditData` column/wrapper, folds UAL Name/Value property bags (`ExtendedProperties`/`Parameters`/…) into objects so rules can match nested values (e.g. `ExtendedProperties.UserAgent`), parses single/pretty-printed record objects, no longer drops events when no time filter is set, parses the `CreationTime` timestamp, and adds an `m365` log-source service. The Azure output profile now surfaces DFIR-relevant M365 fields (`Workload`, `Operation`, `Result`, `User`, `SrcIP`, `TargetObject`, `UserAgent`, `AppId`, `LogonError`, and a `Details` summary of the change's `Parameters`/`ModifiedProperties`) instead of the previously empty Azure-Monitor-only columns. (#129) (@YamatoSecurity)
- Added `--file-date-from/--file-date-to` options that filter objects by their S3 key date prefix, distinct from the existing `--timeline-start/--timeline-end` options, which operates on in-file event timestamps. (#118) (@fukusuket)
- Added `-output-type` option for the `aws-ct-summary` command to output in JSON. (#123) (@fukusuket)
- `aws-ct-metrics` can now aggregate several fields in a single scan and enrich the results. `-F, --field-name` takes a comma-separated list (e.g. `-F sourceIPAddress,userAgent,userIdentity.arn,awsRegion,userIdentity.accessKeyId`) and tallies every field in one pass over the logs, instead of requiring a full scan per field; each value additionally reports the `FirstSeen`/`LastSeen` of that value; `-G, --geo-ip` adds `SrcASN`/`SrcCity`/`SrcCountry` columns for values that parse as IP addresses; `-t, --output-type` writes csv/json/jsonl/duckdb (the DuckDB output is a single queryable `metrics` table); and `-s, --include-sts-keys` matches `aws-ct-summary` by excluding temporary `ASIA...` STS keys unless asked for. Events that do not have the requested field are now counted as `-` rather than dropped, so the percentages are a share of every event scanned. `-F` is also validated against the CloudTrail record fields before the scan starts, so a mis-cased name fails immediately with `'sourceIPaddress' is not a CloudTrail field. Did you mean 'sourceIPAddress'?` instead of scanning the whole dataset to report `-` for every event; any sub-path of an API-specific container (`requestParameters`, `responseElements`, `additionalEventData`, ...) is still accepted as-is. (Breaking: the CSV columns changed from `EventName,Percent,Total` to `Field,Value,Count,Percent,FirstSeen,LastSeen`.) (@fukusuket)

**Bug Fixes:**

- `--geo-ip` reported every routable IPv6 address as `Private` and never looked it up: `2000::/3`, the entire IPv6 global unicast space, was listed as a private range. Public addresses such as a Japanese consumer ISP or an Azure sign-in from anywhere rendered `SrcASN: Private` / `SrcCountry: -`, which does not just omit the geolocation but asserts something untrue — an analyst reading `Private` concludes the traffic was internal. IPv6 is now geolocated like IPv4; unspecified, link-local, unique-local and multicast addresses keep their placeholders. (#182) (@YamatoSecurity)
- `--geo-ip` left the geolocation columns empty whenever an earlier field in the profile's `SrcIP` fallback list was present but unusable. The lookup took the first candidate that *existed* and only then tried to parse it, so a `claims.ipaddr` holding `""`, `"-"`, a `host:port` pair (the common M365 `ClientIP` shape) or any other non-IP ended the search and the routable address sitting in `callerIpAddress` was never consulted — `SrcASN`/`SrcCity`/`SrcCountry` rendered `-` for a record that plainly carried a public IP. The search now takes the first candidate that parses as an IP address, and the `SrcIP` column resolves through the same selector, so the address displayed and the address geolocated are always the same field. When no candidate parses, `SrcIP` still shows what the log recorded (an AWS-service event writes `cloudtrail.amazonaws.com` there) and the geo columns show `-`. (#183) (@YamatoSecurity)
- The `aws-ct-metrics` table and CSV always labelled the first column `EventName`, even when `-F` aggregated a different field, so a run over `sourceIPAddress` produced a column of IP addresses headed `EventName`. The column is now named after the field that was actually aggregated. The command also silently overwrote an existing `-o` file; overwriting now requires `-C, --clobber`, as it does for every other command. Values with equal counts are additionally sorted by value, so repeated runs produce byte-identical output instead of shuffling rows in `HashMap` order. (@fukusuket)
- The `Results Summary` "Data reduction" line panicked (`attempt to subtract with overflow`) in debug builds — or printed a nonsensical ~1.8×10¹⁹ count in release, or `NaN%` on empty input — because `event_with_hits` (which correlation results increment for events already counted by the base scan) could exceed `total_events`. The count now saturates and the percentage is guarded against an empty dataset. (#163) (@YamatoSecurity)
- `aws-ct-summary` reported the wrong per-entry time range: the `first_seen`/`last_seen` of every summarized region, source IP, access key, user agent, and API were seeded once from the dataset-global min/max at the moment the key was first inserted and never updated, so they showed the whole dataset's span rather than that entry's own first/last occurrence. Each entry now tracks the first/last event time of the events that actually hit it. (#160) (@YamatoSecurity)
- Scanning now warns (`[WARNING] Skipping <file>: <reason>`) when it skips an input file it could not read — permission denied, non-UTF-8 content, a file removed mid-scan, or a corrupt/oversized `.gz` — instead of silently dropping it. Previously such a file was counted in the total but skipped with no indication, so the reported coverage was overstated. Applies to both the directory scan and single-file input, and the gzip size-cap warning was moved to this single call-site path. (#161) (@YamatoSecurity)
- `aws-ct-search` no longer panics on an invalid `--regex` value (it was compiled with `.expect()`); an invalid pattern now prints a clear error and exits cleanly. A malformed `--filter` missing the `FIELD:VALUE` colon — previously silently ignored — is now rejected up front. And `aws-ct-summary`'s warning when the abused-AWS-API list can't be opened now names the path it looked for and states that all API calls will be classified as non-abused. (#162) (@YamatoSecurity)
- `--geo-ip` enrichment (`SrcASN`/`SrcCity`/`SrcCountry`) was a silent no-op for `azure-timeline`/M365 logs: the source IP was resolved from a hardcoded `sourceIPAddress` field, which only exists in AWS CloudTrail. The Azure/M365 profile maps `SrcIP` to `callerIpAddress`/`ClientIP`/etc., so those columns always rendered `-` even for events with a routable public IP. The lookup now resolves the source IP from the profile's `SrcIP` field spec (the same `|`-separated fallback used for other columns), so Azure/M365 enrich just like AWS. (#159) (@YamatoSecurity)
- Malformed `--timeline-start` / `--timeline-end` / `--time-offset` values are now rejected up front with a clear error, instead of being parsed per-event and silently dropping **every** event (empty timeline, no warning) — e.g. a plain `--timeline-start 2024-01-01` instead of full RFC 3339. Also fixed a `parse_offset` panic on an empty offset, trailing whitespace, or a multibyte trailing character (the split index was taken from the untrimmed length). (#150) (@YamatoSecurity)
- Fixed a panic (`byte index 24 is not a char boundary`) when the end-of-scan "Rule Authors" summary truncated an author name longer than 27 bytes whose 24th byte fell mid-codepoint — routine for Japanese/CJK and other non-ASCII author names common in Sigma rule packs. Truncation now counts and cuts by characters, not bytes, so the completed run's output is no longer discarded. (#148) (@YamatoSecurity)
- Neutralized CSV/spreadsheet formula injection (CWE-1236) in report output. CSV cells come from attacker-influenceable cloud-log fields (`userAgent`, principal ARNs, error strings, …); a value beginning with `=`, `+`, `-`, `@`, tab, or CR would be evaluated as a formula when the report is opened in Excel/LibreOffice/Sheets. Such values are now prefixed with an apostrophe (spreadsheets treat it as a force-text marker) at all CSV sinks; JSON/JSONL and stdout are unchanged. (#146) (@YamatoSecurity)
- Bounded gzip decompression to stop a decompression-bomb OOM: a crafted or corrupt `.gz` file anywhere in the scanned tree could inflate to many GB (DEFLATE reaches ~1032:1) and get the entire scan OOM-killed. `.gz` inputs are now capped at 3 GiB decompressed, and an over-limit file is skipped with a warning instead of aborting the run. (#147) (@YamatoSecurity)
- `--geo-ip` corrupted the timeline output: when a record's `sourceIPAddress` was not a parseable IP address (routine for AWS-service events such as `cloudtrail.amazonaws.com`), the GeoIP lookup returned that raw string for *every* output column, overwriting `Timestamp`, `EventName`, `RuleTitle`, etc. Enrichment is now scoped to the `SrcASN`/`SrcCity`/`SrcCountry` columns only, which fall back to `-` when the address cannot be resolved. (#145) (@YamatoSecurity)
- Hardened the input/filesystem edge cases that previously aborted a scan with a Rust panic and backtrace: a non-UTF-8 filename anywhere in the scanned tree (which killed the initial file count before any results), an unreadable subdirectory or a file removed mid-scan, and an unwritable `--output` path now produce a clean, actionable error instead — the walk errors are reported and the output error exits non-zero with a `Cannot write to output file …` message. Applies across `aws-ct-timeline`, `azure-timeline`, `aws-ct-search`, `aws-ct-metrics`, and `aws-ct-summary`. Non-UTF-8 filenames are now read (the real path is kept through the scan pipeline) instead of being counted but skipped, and `aws-ct-summary`'s JSON/JSONL output also reports an unwritable `--output` path cleanly. (#149) (@YamatoSecurity)
- The `aws-ct-timeline`, `aws-ct-metrics`, `aws-ct-search`, and `aws-ct-summary` commands silently dropped JSONL input (one CloudTrail event, or a `{ "Records": [...] }` batch, per line): the parsers read the whole file as a single JSON document and returned no events when that failed. They now fall back to per-line JSONL parsing, and `.jsonl` files are discovered and read. (#139) (@YamatoSecurity)
- `-T, --no-frequency-timeline` option was not working so we removed it. Also fixed a logic bug in the authors display. (#110) (@fukusuket)
- Output file would get saved even if there were no results. (#114) (@fukusuket)
- `aws-ct-summary` would panic when processing a corrupt or imcomplete log file. (#119) (@fukusuket)
- `--geo-ip` would panic at startup (`invalid IP address syntax`) because the abbreviated CIDR strings used for the private-IP check (e.g. `10/8`, `172.16/12`, `2000::/3`) are no longer accepted by the `cidr` crate. Dropped the `cidr-utils` dependency and check private ranges directly with `std`'s `Ipv4Addr::is_private()` and a manual IPv6 prefix match; also populated the previously unused GeoIP country/city caches. (#132) (@fukusuket)

## 1.1.0 [2025/08/14] - Obon Release

**Enhancements:**

- `-R, --raw-output` now outputs raw logs to the terminal when `-o` is not specified. (#101) (@fukusuket)

## 1.0.1 [2025/08/07] - Black Hat Arsenal USA 2025 Release

**Bug Fixes:**

- Better error handling for invalid file and directory input. (#99) (@fukusuket)

## 1.0.0 [2025/07/31] - Black Hat Arsenal USA 2025 Release

**New Features:**

- Added support for correlation rules (`event_count`, `value_count`, `temporal`, `temporal_order`) for the `aws-ct-timeline` command. (#97) (@fukusuket)

**Enhancements:**

- Level names are now abbreviated in `aws-ct-timeline`. (#68) (@fukusuket)
- Error message output when no rules are found. (#76) (@fukusuket)
- Added `--timeline-offset`, `--timeline-start` and `--timeline-end` options to the `aws-ct-timeline` command. (#58) (@fukusuket)
- `aws-ct-timeline` now runs with multi-threading. (#32, #93) (@hach1yon)
 
## 0.2.1 [2025/05/25] - AUSCERT/SINCON Release 2

- Fixed the release name and updated the readme. (@yamatosecurity)

## 0.2.0 [2025/05/22] - AUSCERT/SINCON Release

**New Features:**

- `aws-ct-summary`: for each unique ARN, creates a summary of total events, regions used, user types, access keys, user agents, etc...  (#53) (@fukusuket)

**Enhancements:**

- Added Maxmind geolocation information to source IP addresses for the `aws-ct-timeline` and `aws-ct-summary` commands. (#16) (@fukusuket)
- Added a `-R, --raw-output` option to the `aws-ct-timeline` command to output the original JSON data when there is a detection. (#67) (@fukusuket)

**Bug Fixes:**

- The CSV headers for the `aws-ct-metrics` command were incorrect. (#72) (@fukusuket)

## 0.1.1 [2025/04/24] - AlphaOne Release

**Bug Fixes:**

- Some Sigma fields were not being outputted properly. (#61) (@fukusuket)

# Initial Release

## 0.1.0 [2025/04/20] - AlphaOne Release

**New Features:**

- `aws-ct-metrics`: create metrics for AWS CloudTrail events
- `aws-ct-timeline`: perform sigma detection on AWS CloudTrail logs
- `update-rules`: update sigma rules
