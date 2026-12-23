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

// Exercise the binary because a fatal CLI error exits the process rather than returning from run().
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::{TempDir, tempdir};

const OLD: &[u8] = b"previous evidence";
const EVENTS: &str = r#"{"Records":[
    {"eventTime":"2026-12-01T12:00:00Z","eventName":"ConsoleLogin"},
    {"eventTime":"2026-12-01T12:00:02Z","eventName":"ConsoleLogin"}
]}"#;
const CORRELATION: &str = r#"title: Repeated login
description: "Keep --- inside a quoted scalar"
level: high
correlation:
  type: event_count
  rules: [Login]
  timespan: 5m
  condition: {gte: 2}
---
title: Login
level: low
logsource: {product: aws, service: cloudtrail}
detection:
  selection: {eventName: ConsoleLogin}
  condition: selection
"#;
const BAD: &str = "title: Broken\ncorrelation:\n  type: nonsense\n  rules: [Login]\n";

fn fixture() -> TempDir {
    let dir = tempdir().unwrap();
    let path = dir.path();
    fs::create_dir(path.join("config")).unwrap();
    fs::create_dir(path.join("rules")).unwrap();
    for source in ["aws", "azure", "gws"] {
        let profile = format!("config/{source}_profile.yaml");
        fs::copy(&profile, path.join(&profile)).unwrap();
    }
    fs::write(path.join("input.json"), EVENTS).unwrap();
    fs::write(path.join("out.csv"), OLD).unwrap();
    dir
}

fn cli(dir: &Path, args: &[&str], code: i32) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_suzaku"))
        .current_dir(dir)
        .args(args)
        .args(["-q", "-K", "-C", "-o", "out.csv"])
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(code), "{args:?}\n{text}");
    if code != 0 {
        assert_eq!(fs::read(dir.join("out.csv")).unwrap(), OLD, "{args:?}");
    }
    text
}

#[test]
fn bad_search_options_leave_prior_results_intact() {
    let dir = fixture();
    for (option, value, error) in [
        ("-F", "missing-colon", "Invalid --filter"),
        ("-F", ":missing-field", "Invalid --filter"),
        ("-r", "[", "Invalid --regex"),
    ] {
        let text = cli(
            dir.path(),
            &[
                "aws-ct-search",
                "-f",
                "input.json",
                "-k",
                "login",
                option,
                value,
            ],
            1,
        );
        assert!(text.contains(error), "{text}");
    }
}

#[test]
fn missing_and_unreadable_profiles_are_clean_errors() {
    let dir = fixture();
    let profile = dir.path().join("config/aws_profile.yaml");
    fs::remove_file(&profile).unwrap();
    let search = ["aws-ct-search", "-f", "input.json", "-k", "login"];
    for bytes in [None, Some(&[0xffu8][..]), Some(&b""[..])] {
        if let Some(bytes) = bytes {
            fs::write(&profile, bytes).unwrap();
        }
        for args in [&search[..], &["aws-ct-timeline", "-f", "input.json"]] {
            let text = cli(dir.path(), args, 1);
            assert!(text.contains("aws_profile.yaml"), "{text}");
        }
    }
}

#[test]
fn a_broken_single_input_fails_in_every_command_before_clobber() {
    let dir = fixture();
    fs::write(dir.path().join("broken.json.gz"), b"not gzip").unwrap();
    // Give each timeline a usable rule so the test reaches input decoding.
    for (index, service) in ["cloudtrail", "activitylogs", "google_workspace.login"]
        .iter()
        .enumerate()
    {
        let rule = format!(
            "title: Test\nlevel: high\nlogsource: {{service: {service}}}\ndetection:\n  selection: {{key: value}}\n  condition: selection\n"
        );
        fs::write(dir.path().join(format!("rules/{index}.yml")), rule).unwrap();
    }
    for cmd in [
        "aws-ct-timeline",
        "azure-timeline",
        "gws-timeline",
        "aws-ct-search",
        "aws-ct-summary",
        "aws-ct-metrics",
    ] {
        let mut args = vec![cmd, "-f", "broken.json.gz"];
        if cmd == "aws-ct-search" {
            args.extend(["-k", "login"]);
        }
        let text = cli(dir.path(), &args, 1);
        assert!(
            text.contains("Could not read broken.json.gz"),
            "{cmd} {text}"
        );
    }
}

#[test]
fn malformed_rules_and_missing_bases_stop_before_scan() {
    let dir = fixture();
    let args = ["aws-ct-timeline", "-f", "input.json"];
    let rule = dir.path().join("rules/test.yml");
    for (yaml, reason) in [
        (BAD.to_owned(), "document 1"),
        (format!("{CORRELATION}---\n{BAD}"), "document 3"),
        (CORRELATION.replace("5m", "0m"), "Timespan"),
        (CORRELATION.replace("[Login]", "[Missing]"), "Missing"),
        (
            CORRELATION.split_once("\n---\n").unwrap().0.to_owned(),
            "missing base",
        ),
    ] {
        fs::write(&rule, yaml).unwrap();
        let text = cli(dir.path(), &args, 1);
        assert!(text.contains("test.yml") && text.contains(reason), "{text}");
    }
    for yaml in [
        "# correlation: just a comment".to_string(),
        CORRELATION.replace("cloudtrail", "google_workspace.login"),
    ] {
        fs::write(&rule, yaml).unwrap();
        let text = cli(dir.path(), &args, 1);
        assert!(text.contains("could not load any rules"), "{text}");
    }
    fs::write(rule, CORRELATION).unwrap();
    let text = cli(dir.path(), &args, 0);
    assert!(text.contains("Total correlation rules:"), "{text}");
    assert!(
        fs::read_to_string(dir.path().join("out.csv"))
            .unwrap()
            .contains("Repeated login")
    );
}

#[test]
fn valid_zero_hits_and_a_directory_with_one_broken_file_still_succeed() {
    let dir = fixture();
    let logs = dir.path().join("logs-codex");
    fs::create_dir(&logs).unwrap();
    fs::write(logs.join("good.json"), EVENTS).unwrap();
    fs::write(logs.join("broken.json.gz"), b"broken gzip").unwrap();
    let text = cli(
        dir.path(),
        &["aws-ct-search", "-d", "logs-codex", "-k", "ConsoleLogin"],
        0,
    );
    assert!(text.contains("Skipped files:"), "{text}");
    let output = dir.path().join("out.csv");
    assert!(
        fs::read_to_string(&output)
            .unwrap()
            .contains("ConsoleLogin")
    );
    cli(
        dir.path(),
        &["aws-ct-search", "-f", "input.json", "-k", "absent"],
        0,
    );
    assert!(!output.exists());
}

#[test]
fn ignored_only_correlation_is_not_counted_as_a_runnable_rule() {
    let dir = fixture();
    let rules = dir.path().join("rules");
    fs::create_dir(rules.join("config")).unwrap();
    let id = "415161e3-975e-432c-bdc9-cc91ac76c5ae";
    fs::write(rules.join("config/aws_ignore_rule_list.txt"), id).unwrap();
    for yaml in [
        format!("id: {id}\n{CORRELATION}"),
        CORRELATION.replace("title: Login", &format!("id: {id}\ntitle: Login")),
    ] {
        fs::write(rules.join("test.yml"), yaml).unwrap();
        let text = cli(dir.path(), &["aws-ct-timeline", "-f", "input.json"], 1);
        assert!(text.contains("could not load any rules"), "{text}");
    }
}
