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

use crate::core::color::SuzakuColor::{Green, Red};
use crate::core::duckdb_out::SuzakuMeta;
use crate::core::log_source::LogSource;
use crate::core::scan::{load_aws_events_from_file, process_events_from_dir};
use crate::core::timeline_writer::{OutputConfig, OutputContext, init_writers, write_record};
use crate::core::util::{fatal_error, load_profile, output_path_info, p, report_unreadable_input};
use crate::option::cli::{CommonOptions, SearchOptions};
use crate::option::geoip::GeoIPSearch;
use crate::option::timefiler::filter_by_time;
use num_format::{Locale, ToFormattedString};
use regex::Regex;
use serde_json::Value;
use sigma_rust::{event_from_json, rule_from_yaml};

pub fn aws_search(options: &SearchOptions, common_opt: &CommonOptions) {
    let no_color = common_opt.no_color;
    let directory = &options.input_opt.directory;
    let file = &options.input_opt.filepath;

    let mut matched_events = 0;
    let mut total_events = 0;
    let mut geo_search = None;
    if let Some(path) = options.output_opt.geo_ip.as_ref() {
        let res = GeoIPSearch::new(path);
        if let Ok(geo) = res {
            geo_search = Some(geo);
        } else {
            p(
                Red.rdg(no_color),
                "Could not find the appropriate MaxMind GeoIP .mmdb database files.\n",
                true,
            );
            return;
        }
    }

    let profile = load_profile(&LogSource::Aws, &geo_search, true);
    let (writers, output_pathes) = init_writers(
        options.output_opt.output.as_ref(),
        &options.output_opt.output_types,
        &profile,
        SuzakuMeta::new("aws-ct-search").with_geoip(geo_search.is_some()),
    )
    .unwrap_or_else(|e| fatal_error(no_color, &e));
    let config = OutputConfig::new(no_color, options.output_opt.raw_output, false, false);
    let mut context =
        OutputContext::new(&profile, &mut geo_search, &config, writers, &output_pathes);

    for filter in &options.filter {
        if !filter.contains(':') {
            fatal_error(
                no_color,
                &format!(
                    "Invalid --filter '{filter}': expected FIELD:VALUE (e.g. eventName:ConsoleLogin)"
                ),
            );
        }
    }
    let filter_conditions = parse_filter_conditions(&options.filter);

    let regex_pattern = match options.regex.as_ref() {
        Some(pattern) => match Regex::new(pattern) {
            Ok(re) => Some(re),
            Err(e) => fatal_error(
                no_color,
                &format!("Invalid --regex pattern '{pattern}': {e}"),
            ),
        },
        None => None,
    };

    let sigma_rule_content = r"title: Dummy rule for Search command
id: 2a2466e1-c0da-434b-a327-57da46cc8dae
status: test
description: ''
author: YamatoSecurity
date: 2025-12-24
logsource:
    product: aws
    service: cloudtrail
detection:
    selection:
        eventName: 'sample'
    condition: selection
level: informational";
    let rule = rule_from_yaml(sigma_rule_content).unwrap();

    context.write_header();

    let mut search_func = |json_values: &[Value]| {
        for json_value in json_values {
            total_events += 1;
            if !filter_by_time(&options.input_opt.time_opt, json_value, "eventTime") {
                continue;
            }

            if !filter_conditions.is_empty() && !matches_filters(json_value, &filter_conditions) {
                continue;
            }
            let json_str = json_value.to_string();
            if !options.keyword.is_empty() {
                let found = if options.preserve_case {
                    options.keyword.iter().any(|k| json_str.contains(k))
                } else {
                    let json_str_lower = json_str.to_lowercase();
                    options
                        .keyword
                        .iter()
                        .any(|k| json_str_lower.contains(&k.to_lowercase()))
                };
                if !found {
                    continue;
                }
            }
            if let Some(ref pattern) = regex_pattern
                && !pattern.is_match(&json_str)
            {
                continue;
            }

            let event = event_from_json(json_value.to_string().as_str());
            if let Ok(event) = event {
                write_record(&event, json_value, Some(&rule), &mut context);
                matched_events += 1;
            }
        }
    };

    let mut scanned_files = 0usize;
    if let Some(d) = directory {
        match process_events_from_dir(
            search_func,
            d,
            options.output_opt.output.is_some(),
            no_color,
            &LogSource::Aws,
            &options.input_opt.file_date_opt,
        ) {
            Ok(files) => scanned_files = files,
            Err(e) => p(
                Red.rdg(no_color),
                &format!("Failed to scan directory {}: {e}", d.display()),
                true,
            ),
        }
    } else if let Some(f) = file {
        match load_aws_events_from_file(f) {
            Ok(events) => {
                search_func(&events);
                scanned_files = 1;
            }
            Err(e) => report_unreadable_input(no_color, f, &e),
        }
    }

    // Flush the writers and, when nothing matched, clean up the empty output files (mirrors the
    // timeline command). Without this, aws-ct-search left a zero-row file behind for every format
    // even though it reports "Results saved: None".
    context.set_scan_stats(Some(scanned_files as i64), Some(total_events as i64));
    context.flush_all();

    display_results(matched_events, total_events, no_color);
    if !output_pathes.is_empty() {
        output_path_info(no_color, &output_pathes, context.has_written);
    }
}

fn parse_filter_conditions(filters: &[String]) -> Vec<(String, String)> {
    let mut conditions = Vec::new();
    for filter in filters {
        if let Some((field, value)) = filter.split_once(':') {
            let value = value.trim_matches('"').trim_matches('\'');
            conditions.push((field.to_string(), value.to_string()));
        }
    }
    conditions
}

fn matches_filters(event: &Value, filters: &[(String, String)]) -> bool {
    for (field, expected_value) in filters {
        let actual_value = get_nested_value(event, field);
        match actual_value {
            Some(val) => {
                let val_str = match val {
                    Value::String(s) => s.clone(),
                    _ => val.to_string().trim_matches('"').to_string(),
                };
                if val_str != *expected_value {
                    return false;
                }
            }
            None => return false,
        }
    }
    true
}

fn get_nested_value(event: &Value, path: &str) -> Option<Value> {
    let parts: Vec<&str> = path.trim_start_matches('.').split('.').collect();
    let mut current = event;

    for part in parts {
        {
            let val = current.get(part)?;
            current = val
        }
    }

    Some(current.clone())
}

fn display_results(matched_events: usize, total_events: usize, no_color: bool) {
    p(Green.rdg(no_color), "Total events scanned: ", false);
    p(None, &total_events.to_formatted_string(&Locale::en), true);
    p(Green.rdg(no_color), "Matching events: ", false);
    p(None, &matched_events.to_formatted_string(&Locale::en), true);
    println!();

    if matched_events == 0 {
        p(None, "No matching events found.", true);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn create_test_event(event_name: &str, user_arn: &str, event_time: &str) -> Value {
        json!({
            "eventVersion": "1.08",
            "userIdentity": {
                "type": "Root",
                "principalId": "123456789012",
                "arn": user_arn,
                "accountId": "123456789012"
            },
            "eventTime": event_time,
            "eventSource": "iam.amazonaws.com",
            "eventName": event_name,
            "awsRegion": "us-east-1",
            "sourceIPAddress": "192.168.1.1",
            "requestParameters": {},
            "responseElements": null
        })
    }

    #[test]
    fn test_parse_filter_conditions() {
        let filters = vec![
            ".eventName:CreateUser".to_string(),
            ".awsRegion:us-east-1".to_string(),
            "nested.field:value".to_string(),
        ];

        let conditions = parse_filter_conditions(&filters);

        assert_eq!(conditions.len(), 3);
        assert_eq!(conditions[0].0, ".eventName");
        assert_eq!(conditions[0].1, "CreateUser");
        assert_eq!(conditions[1].0, ".awsRegion");
        assert_eq!(conditions[1].1, "us-east-1");
    }

    #[test]
    fn test_parse_filter_conditions_with_quotes() {
        let filters = vec![r#".userIdentity.arn:"arn:aws:iam::123456:user/test""#.to_string()];

        let conditions = parse_filter_conditions(&filters);

        assert_eq!(conditions.len(), 1);
        assert_eq!(conditions[0].0, ".userIdentity.arn");
        assert_eq!(conditions[0].1, "arn:aws:iam::123456:user/test");
    }

    #[test]
    fn test_get_nested_value() {
        let event = json!({
            "eventName": "CreateUser",
            "userIdentity": {
                "type": "Root",
                "arn": "arn:aws:iam::123456:root"
            },
            "nested": {
                "deep": {
                    "value": "test"
                }
            }
        });

        // Test simple field
        let value = get_nested_value(&event, "eventName");
        assert_eq!(value, Some(json!("CreateUser")));

        // Test nested field
        let value = get_nested_value(&event, "userIdentity.type");
        assert_eq!(value, Some(json!("Root")));

        // Test deeply nested field
        let value = get_nested_value(&event, "nested.deep.value");
        assert_eq!(value, Some(json!("test")));

        // Test with leading dot
        let value = get_nested_value(&event, ".userIdentity.arn");
        assert_eq!(value, Some(json!("arn:aws:iam::123456:root")));

        // Test non-existent field
        let value = get_nested_value(&event, "nonexistent");
        assert_eq!(value, None);
    }

    #[test]
    fn test_matches_filters_single_field() {
        let event = create_test_event(
            "CreateUser",
            "arn:aws:iam::123456789012:root",
            "2021-07-05T13:03:37Z",
        );

        let filters = vec![("eventName".to_string(), "CreateUser".to_string())];

        assert!(matches_filters(&event, &filters));

        let filters = vec![("eventName".to_string(), "DeleteUser".to_string())];

        assert!(!matches_filters(&event, &filters));
    }

    #[test]
    fn test_matches_filters_nested_field() {
        let event = create_test_event(
            "CreateUser",
            "arn:aws:iam::123456789012:root",
            "2021-07-05T13:03:37Z",
        );

        let filters = vec![("userIdentity.type".to_string(), "Root".to_string())];

        assert!(matches_filters(&event, &filters));

        let filters = vec![("userIdentity.type".to_string(), "IAMUser".to_string())];

        assert!(!matches_filters(&event, &filters));
    }

    #[test]
    fn test_matches_filters_multiple_conditions() {
        let event = create_test_event(
            "CreateUser",
            "arn:aws:iam::123456789012:root",
            "2021-07-05T13:03:37Z",
        );

        let filters = vec![
            ("eventName".to_string(), "CreateUser".to_string()),
            ("awsRegion".to_string(), "us-east-1".to_string()),
        ];

        assert!(matches_filters(&event, &filters));

        let filters = vec![
            ("eventName".to_string(), "CreateUser".to_string()),
            ("awsRegion".to_string(), "eu-west-1".to_string()),
        ];

        assert!(!matches_filters(&event, &filters));
    }

    #[test]
    fn test_matches_filters_with_arn() {
        let event = create_test_event(
            "CreateUser",
            "arn:aws:iam::143434273843:user/christophe",
            "2021-07-05T13:03:37Z",
        );

        let filters = vec![(
            "userIdentity.arn".to_string(),
            "arn:aws:iam::143434273843:user/christophe".to_string(),
        )];

        assert!(matches_filters(&event, &filters));
    }

    #[test]
    fn test_parse_filter_conditions_empty() {
        let filters: Vec<String> = vec![];
        let conditions = parse_filter_conditions(&filters);
        assert_eq!(conditions.len(), 0);
    }

    #[test]
    fn test_matches_filters_empty() {
        let event = create_test_event(
            "CreateUser",
            "arn:aws:iam::123456789012:root",
            "2021-07-05T13:03:37Z",
        );

        let filters: Vec<(String, String)> = vec![];
        assert!(matches_filters(&event, &filters));
    }

    #[test]
    fn test_get_nested_value_array() {
        let event = json!({
            "items": [
                {"name": "item1"},
                {"name": "item2"}
            ]
        });

        let value = get_nested_value(&event, "items");
        assert!(value.is_some());
        assert!(value.unwrap().is_array());
    }

    #[test]
    fn test_matches_filters_numeric_value() {
        let event = json!({
            "eventName": "CreateUser",
            "responseElements": {
                "user": {
                    "userId": 12345
                }
            }
        });

        // Numeric values should be stringified for comparison
        let filters = vec![(
            "responseElements.user.userId".to_string(),
            "12345".to_string(),
        )];

        assert!(matches_filters(&event, &filters));
    }

    #[test]
    fn test_matches_filters_boolean_value() {
        let event = json!({
            "eventName": "CreateUser",
            "readOnly": true
        });

        let filters = vec![("readOnly".to_string(), "true".to_string())];

        assert!(matches_filters(&event, &filters));
    }

    #[test]
    fn test_parse_filter_invalid_format() {
        let filters = vec!["invalidformat".to_string(), "another:valid:one".to_string()];

        let conditions = parse_filter_conditions(&filters);

        // Only the valid one with a colon should be parsed
        assert_eq!(conditions.len(), 1);
        assert_eq!(conditions[0].0, "another");
        assert_eq!(conditions[0].1, "valid:one");
    }
}
