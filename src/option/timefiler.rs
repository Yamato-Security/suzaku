// SPDX-License-Identifier: RPL-1.5
//
// Unless explicitly acquired and licensed from Licensor under another license, the contents of
// this file are subject to the Reciprocal Public License ("RPL") Version 1.5, or subsequent
// versions as allowed by the RPL, and You may not copy or use this file in either source code
// or executable form, except in compliance with the terms and conditions of the RPL.
//
// All software distributed under the RPL is provided strictly on an "AS IS" basis, WITHOUT
// WARRANTY OF ANY KIND, EITHER EXPRESS OR IMPLIED, AND LICENSOR HEREBY DISCLAIMS ALL SUCH
// WARRANTIES, INCLUDING WITHOUT LIMITATION, ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
// PARTICULAR PURPOSE, QUIET ENJOYMENT, OR NON-INFRINGEMENT. See the RPL for specific language
// governing rights and limitations under the RPL.

use crate::option::cli::{FileDateOption, TimeOption};
use chrono::{DateTime, Duration, NaiveDateTime, Utc};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

static DATE_PATH_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[/\\](\d{4})[/\\](\d{2})[/\\](\d{2})[/\\]")
        .expect("DATE_PATH_RE regex pattern is invalid")
});

/// Resolve a possibly nested, dot-separated key (`id.time`) against a raw log record.
///
/// `Value::get` reads a top-level key only, so a profile `Timestamp` spec that names a nested
/// field — Google Workspace's `.id.time` — resolved to nothing here and every event was dropped
/// the moment a time filter was given. Flat keys still take the first (and only) step, so the
/// AWS/Azure behaviour is unchanged.
fn lookup_path<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    key.split('.')
        .try_fold(value, |current, segment| current.get(segment))
}

pub fn filter_by_time(opt: &TimeOption, value: &Value, ts_key: &str) -> bool {
    // With no time constraints, keep every event. Events whose timestamp field is
    // absent or in an unrecognized format must not be silently dropped just
    // because we could not read their time (e.g. M365 UAL uses `CreationTime`).
    if opt.timeline_start.is_none() && opt.timeline_end.is_none() && opt.time_offset.is_none() {
        return true;
    }

    let keys: Vec<&str> = ts_key
        .split('|')
        .map(|k| k.trim_start_matches('.'))
        .collect();

    let event_time_str = keys
        .iter()
        .find_map(|k| lookup_path(value, k.trim()).and_then(|v| v.as_str()));

    let event_time_str = match event_time_str {
        Some(s) => s,
        None => return false,
    };
    let event_time = match parse_event_time(event_time_str) {
        Some(dt) => dt,
        None => return false,
    };
    if let Some(start) = &opt.timeline_start {
        let start_time = match DateTime::parse_from_rfc3339(start) {
            Ok(dt) => dt.with_timezone(&Utc),
            Err(_) => return false,
        };
        if event_time < start_time {
            return false;
        }
    }
    if let Some(end) = &opt.timeline_end {
        let end_time = match DateTime::parse_from_rfc3339(end) {
            Ok(dt) => dt.with_timezone(&Utc),
            Err(_) => return false,
        };
        if event_time > end_time {
            return false;
        }
    }
    if let Some(offset) = &opt.time_offset {
        let now = Utc::now();
        let duration = match parse_offset(offset) {
            Some(d) => d,
            None => return false,
        };
        // An offset that reaches back past the earliest date chrono can represent (about
        // 262,000 years, e.g. `300000y`) has no lower bound, so it keeps every event. Plain
        // `now - duration` panics with "`DateTime - TimeDelta` overflowed" there.
        if now
            .checked_sub_signed(duration)
            .is_some_and(|cutoff| event_time < cutoff)
        {
            return false;
        }
    }
    true
}
/// Filter files by their path date structure (YYYY/MM/DD).
/// Intended for AWSLogs S3-compatible paths like `AWSLogs/{account}/{service}/{region}/YYYY/MM/DD/`.
/// If no date pattern is found in the path (e.g. Azure logs), the file is passed through (returns true).
pub fn filter_file_by_date_path(opt: &FileDateOption, path: &str) -> bool {
    if opt.file_date_from.is_none() && opt.file_date_to.is_none() {
        return true;
    }
    let Some(caps) = DATE_PATH_RE.captures(path) else {
        // No YYYY/MM/DD pattern found; pass through (e.g. Azure paths)
        return true;
    };
    // Compose as YYYYMMDD for direct lexicographic comparison with user input
    let file_date = format!("{}{}{}", &caps[1], &caps[2], &caps[3]);
    if let Some(from) = &opt.file_date_from
        && file_date.as_str() < from.as_str()
    {
        return false;
    }
    if let Some(to) = &opt.file_date_to
        && file_date.as_str() > to.as_str()
    {
        return false;
    }
    true
}

/// Parse an event timestamp string across the formats seen in Azure/M365 logs:
/// RFC3339 (`...Z`/offset), a fractional-second UTC form, and the timezone-less
/// naive form used by M365 Unified Audit Log `CreationTime` (assumed UTC).
fn parse_event_time(s: &str) -> Option<DateTime<Utc>> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Some(dt.with_timezone(&Utc));
    }
    if let Ok(dt) = s.parse::<DateTime<Utc>>() {
        return Some(dt);
    }
    for fmt in [
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
    ] {
        if let Ok(ndt) = NaiveDateTime::parse_from_str(s, fmt) {
            return Some(DateTime::<Utc>::from_naive_utc_and_offset(ndt, Utc));
        }
    }
    None
}

pub(crate) fn parse_offset(offset: &str) -> Option<Duration> {
    let offset = offset.trim();
    // Split off the trailing unit character safely. The previous code computed the split
    // index from the *untrimmed* length and applied it to the *trimmed* string, which
    // panicked on an empty offset, trailing whitespace, or a multibyte trailing character.
    let mut chars = offset.chars();
    let unit = chars.next_back()?; // None => empty input, no panic
    let num = chars.as_str(); // everything before the unit character
    let n: i64 = num.parse().ok()?;
    // A zero or negative offset puts the `now - duration` cutoff at or after the present, so
    // every past event would be dropped and the scan would silently come back empty.
    if n <= 0 {
        return None;
    }
    // Use checked multiplication and chrono's non-panicking `try_*` constructors so a huge
    // numeric offset (e.g. `9223372036854775807y`) is rejected as `None` instead of panicking
    // with "attempt to multiply with overflow" / an out-of-range `Duration`.
    match unit {
        'y' => Duration::try_days(n.checked_mul(365)?),
        'M' => Duration::try_days(n.checked_mul(30)?),
        'd' => Duration::try_days(n),
        'h' => Duration::try_hours(n),
        'm' => Duration::try_minutes(n),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::option::cli::FileDateOption;
    use serde_json::json;

    // A profile `Timestamp` spec may name a nested field (Google Workspace uses `.id.time`).
    // Before `lookup_path`, `Value::get("id.time")` returned `None` and a time filter dropped
    // every Google Workspace event.
    #[test]
    fn filter_by_time_resolves_a_nested_timestamp_key() {
        let opt = TimeOption {
            timeline_start: Some("2024-01-01T00:00:00Z".to_string()),
            timeline_end: Some("2024-01-31T00:00:00Z".to_string()),
            time_offset: None,
        };
        let inside = json!({"id": {"time": "2024-01-15T10:20:30.123Z"}});
        let outside = json!({"id": {"time": "2025-01-01T00:00:00.000Z"}});
        assert!(filter_by_time(&opt, &inside, "id.time"));
        assert!(!filter_by_time(&opt, &outside, "id.time"));
        // A record without the nested field is still excluded rather than panicking.
        assert!(!filter_by_time(&opt, &json!({"id": {}}), "id.time"));
    }

    // --- filter_file_by_date_path tests ---

    #[test]
    fn test_filter_file_no_option_passes_through() {
        let opt = FileDateOption::default();
        assert!(filter_file_by_date_path(
            &opt,
            "AWSLogs/123/CloudTrail/us-east-1/2024/01/15/xxx.json.gz"
        ));
    }

    #[test]
    fn test_filter_file_within_range() {
        let opt = FileDateOption {
            file_date_from: Some("20240101".to_string()),
            file_date_to: Some("20240131".to_string()),
        };
        assert!(filter_file_by_date_path(
            &opt,
            "AWSLogs/123/CloudTrail/ap-northeast-1/2024/01/15/xxx.json.gz"
        ));
    }

    #[test]
    fn test_filter_file_before_range() {
        let opt = FileDateOption {
            file_date_from: Some("20240201".to_string()),
            file_date_to: None,
        };
        assert!(!filter_file_by_date_path(
            &opt,
            "AWSLogs/123/CloudTrail/ap-northeast-1/2024/01/15/xxx.json.gz"
        ));
    }

    #[test]
    fn test_filter_file_after_range() {
        let opt = FileDateOption {
            file_date_from: None,
            file_date_to: Some("20240110".to_string()),
        };
        assert!(!filter_file_by_date_path(
            &opt,
            "AWSLogs/123/CloudTrail/ap-northeast-1/2024/01/15/xxx.json.gz"
        ));
    }

    #[test]
    fn test_filter_file_on_boundary_from() {
        let opt = FileDateOption {
            file_date_from: Some("20240115".to_string()),
            file_date_to: None,
        };
        assert!(filter_file_by_date_path(
            &opt,
            "AWSLogs/123/CloudTrail/ap-northeast-1/2024/01/15/xxx.json.gz"
        ));
    }

    #[test]
    fn test_filter_file_on_boundary_to() {
        let opt = FileDateOption {
            file_date_from: None,
            file_date_to: Some("20240115".to_string()),
        };
        assert!(filter_file_by_date_path(
            &opt,
            "AWSLogs/123/CloudTrail/ap-northeast-1/2024/01/15/xxx.json.gz"
        ));
    }

    #[test]
    fn test_filter_file_no_date_pattern_passes_through() {
        // Azure-style path without YYYY/MM/DD structure passes through
        let opt = FileDateOption {
            file_date_from: Some("20240101".to_string()),
            file_date_to: Some("20241231".to_string()),
        };
        assert!(filter_file_by_date_path(
            &opt,
            "/logs/azure/auditlogs_2024_01_15.json"
        ));
    }

    #[test]
    fn test_filter_file_windows_path_separators() {
        // Windows-style path with backslash separators should match correctly
        let opt = FileDateOption {
            file_date_from: Some("20240101".to_string()),
            file_date_to: Some("20240131".to_string()),
        };
        assert!(filter_file_by_date_path(
            &opt,
            r"AWSLogs\123\CloudTrail\us-east-1\2024\01\15\xxx.json.gz"
        ));
    }

    // --- filter_by_time tests ---

    #[test]
    fn test_filter_by_time_within_range() {
        let opt = TimeOption {
            timeline_start: Some("2024-08-18T12:00:00Z".to_string()),
            timeline_end: Some("2024-08-18T14:00:00Z".to_string()),
            time_offset: None,
        };
        let value = json!({ "eventTime": "2024-08-18T13:00:00Z" });
        assert!(filter_by_time(&opt, &value, "eventTime"));
    }

    #[test]
    fn test_filter_by_time_outside_range() {
        let opt = TimeOption {
            timeline_start: Some("2024-08-18T12:00:00Z".to_string()),
            timeline_end: Some("2024-08-18T14:00:00Z".to_string()),
            time_offset: None,
        };
        let value = json!({ "eventTime": "2024-08-18T15:00:00Z" });
        assert!(!filter_by_time(&opt, &value, "eventTime"));
    }

    #[test]
    fn test_filter_by_time_with_offset() {
        let opt = TimeOption {
            timeline_start: None,
            timeline_end: None,
            time_offset: Some("1h".to_string()),
        };
        let value = json!({ "eventTime": (Utc::now() - Duration::minutes(30)).to_rfc3339() });
        assert!(filter_by_time(&opt, &value, "eventTime"));
    }

    #[test]
    fn test_filter_by_time_with_invalid_event_time() {
        let opt = TimeOption {
            timeline_start: Some("2024-08-18T12:00:00Z".to_string()),
            timeline_end: Some("2024-08-18T14:00:00Z".to_string()),
            time_offset: None,
        };
        let value = json!({ "eventTime": "invalid-date" });
        assert!(!filter_by_time(&opt, &value, "eventTime"));
    }

    #[test]
    fn test_filter_by_time_eventtime_format() {
        let opt = TimeOption {
            timeline_start: Some("2023-07-10T10:00:00Z".to_string()),
            timeline_end: Some("2023-07-10T12:00:00Z".to_string()),
            time_offset: None,
        };
        let value = json!({ "eventTime": "2023-07-10T11:42:36Z" });
        assert!(filter_by_time(&opt, &value, "eventTime"));
    }

    #[test]
    fn test_filter_by_time_time_format() {
        let opt = TimeOption {
            timeline_start: Some("2022-05-13T13:00:00Z".to_string()),
            timeline_end: Some("2022-05-13T14:00:00Z".to_string()),
            time_offset: None,
        };
        let value = json!({ "time": "2022-05-13T13:38:44.5454572Z" });
        assert!(filter_by_time(&opt, &value, "time"));
    }

    #[test]
    fn test_filter_by_time_no_filter_keeps_event_without_timestamp_field() {
        // With no time constraints, an event whose timestamp key is absent (e.g.
        // M365 UAL, which uses CreationTime) must still be kept, not dropped.
        let opt = TimeOption {
            timeline_start: None,
            timeline_end: None,
            time_offset: None,
        };
        let value = json!({ "Operation": "UserLoggedIn" });
        assert!(filter_by_time(
            &opt,
            &value,
            "time|.eventTimestamp|.CreationTime"
        ));
    }

    #[test]
    fn test_filter_by_time_creationtime_naive_format() {
        // M365 UAL CreationTime has no timezone; it is treated as UTC.
        let opt = TimeOption {
            timeline_start: Some("2023-11-21T23:00:00Z".to_string()),
            timeline_end: Some("2023-11-22T00:00:00Z".to_string()),
            time_offset: None,
        };
        let value = json!({ "CreationTime": "2023-11-21T23:44:05" });
        assert!(filter_by_time(
            &opt,
            &value,
            "time|.eventTimestamp|.CreationTime"
        ));
    }

    #[test]
    fn test_filter_by_time_event_timestamp_format() {
        let opt = TimeOption {
            timeline_start: Some("2025-11-30T01:00:00Z".to_string()),
            timeline_end: Some("2025-11-30T02:00:00Z".to_string()),
            time_offset: None,
        };
        let value = json!({ "eventTimestamp": "2025-11-30T01:45:06.4650448Z" });
        assert!(filter_by_time(&opt, &value, "eventTimestamp"));
    }

    #[test]
    fn filter_by_time_keeps_events_when_the_offset_reaches_past_the_earliest_date() {
        let value = json!({ "eventTime": "2024-01-01T00:00:00Z" });
        for offset in ["300000y", "100000000d"] {
            let opt = TimeOption {
                timeline_start: None,
                timeline_end: None,
                time_offset: Some(offset.to_string()),
            };
            assert!(filter_by_time(&opt, &value, "eventTime"), "{offset}");
        }
    }

    #[test]
    fn parse_offset_accepts_valid_offsets() {
        assert_eq!(parse_offset("30d"), Some(Duration::days(30)));
        assert_eq!(parse_offset("1y"), Some(Duration::days(365)));
        assert_eq!(parse_offset("3M"), Some(Duration::days(90)));
        assert_eq!(parse_offset("24h"), Some(Duration::hours(24)));
        assert_eq!(parse_offset(" 30m "), Some(Duration::minutes(30))); // trimmed
    }

    #[test]
    fn parse_offset_rejects_malformed_without_panicking() {
        // These inputs previously panicked (empty, whitespace-only, multibyte trailing char,
        // or a bad unit) because the split index came from the untrimmed length.
        assert_eq!(parse_offset(""), None);
        assert_eq!(parse_offset("   "), None);
        assert_eq!(parse_offset("あ"), None);
        assert_eq!(parse_offset("30あ"), None);
        assert_eq!(parse_offset("30x"), None);
        assert_eq!(parse_offset("d"), None); // no number
    }

    #[test]
    fn parse_offset_rejects_zero_and_negative() {
        for offset in ["0d", "0h", "-0m", "-5d", "-1y"] {
            assert_eq!(parse_offset(offset), None, "{offset}");
        }
    }

    #[test]
    fn parse_offset_rejects_overflowing_offsets_without_panicking() {
        // Very large numeric offsets previously panicked with "attempt to multiply with
        // overflow" (or an out-of-range chrono Duration), reachable via the clap value parser.
        assert_eq!(parse_offset("9223372036854775807y"), None); // i64::MAX * 365 overflows
        assert_eq!(parse_offset("-9223372036854775808y"), None); // i64::MIN * 365 overflows
        assert_eq!(parse_offset("9223372036854775807d"), None); // out of chrono Duration range
        assert_eq!(parse_offset("9223372036854775807h"), None);
        assert_eq!(parse_offset("9223372036854775807m"), None);
    }
}
