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

use crate::cmd::aws::aws_metrics::aws_metrics;
use crate::cmd::aws::aws_search::aws_search;
use crate::cmd::aws::aws_summary::aws_summary;
use crate::cmd::aws::aws_timeline::aws_timeline;

use crate::cmd::azure::azure_timeline::azure_timeline;
use crate::cmd::gws::gws_timeline::gws_timeline;
use chrono::Local;
use clap::{CommandFactory, Parser};
use cmd::update::start_update_rules;
use core::color::SuzakuColor::{Green, Orange};
use core::errorlog;
use core::timeline_writer::resolve_output_paths;
use core::util::{check_path_exists, error_msg, p, set_rayon_threat_number};
use libmimalloc_sys::mi_stats_print_out;
use mimalloc::MiMalloc;
use option::cli::Commands::{
    AwsCtMetrics, AwsCtSearch, AwsCtSummary, AwsCtTimeline, AzureTimeline, GwsTimeline, UpdateRules,
};
use option::cli::{Cli, Commands, OutputFormat, RELEASE_NAME, TimeOption, VERSION};
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;
use std::ptr::null_mut;
use std::time::Instant;
use std::{env, fs, io};

mod cmd;
mod core;
mod option;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.len() == 1
        || args.len() == 2
            && (args.contains(&String::from("-h")) || args.contains(&String::from("--help")))
    {
        display_logo(false, false, false, true);
        // Ignore write errors: the reader may close the pipe early, as `suzaku | head` does.
        Cli::command().print_help().ok();
        return ExitCode::SUCCESS;
    }

    let start = Instant::now();
    let cmd = &Cli::parse().cmd;
    let no_color = match cmd {
        AwsCtTimeline { common_opt, .. }
        | AwsCtSearch { common_opt, .. }
        | AwsCtMetrics { common_opt, .. }
        | AwsCtSummary { common_opt, .. }
        | UpdateRules { common_opt }
        | AzureTimeline { common_opt, .. }
        | GwsTimeline { common_opt, .. } => common_opt.no_color,
    };

    if !run(cmd, no_color) {
        return ExitCode::FAILURE;
    }

    // Warnings and errors went to the error log instead of the terminal, so point at it
    // once here — otherwise a run that skipped half its files would look completely clean.
    print_error_log_info(no_color);

    // Print elapsed time
    let duration = start.elapsed();
    let hours = duration.as_secs() / 3600;
    let minutes = (duration.as_secs() % 3600) / 60;
    let seconds = duration.as_secs() % 60;
    p(Green.rdg(no_color), "Elapsed time: ", false);
    p(
        None,
        &format!("{hours:02}:{minutes:02}:{seconds:02}\n"),
        true,
    );

    let debug = match cmd {
        AwsCtTimeline { common_opt, .. }
        | AwsCtSearch { common_opt, .. }
        | AwsCtMetrics { common_opt, .. }
        | AwsCtSummary { common_opt, .. }
        | AzureTimeline { common_opt, .. }
        | GwsTimeline { common_opt, .. }
        | UpdateRules { common_opt } => common_opt.debug,
    };

    // Print issue reporting info for timeline commands
    if matches!(
        cmd,
        AwsCtTimeline { .. } | AzureTimeline { .. } | GwsTimeline { .. }
    ) && !debug
    {
        print_issue_reporting_info(no_color);
    }

    if debug {
        println!("Memory usage stats:");
        unsafe {
            mi_stats_print_out(None, null_mut());
        }
    }

    ExitCode::SUCCESS
}

/// Validate the options that clap cannot check on its own and run the command. Returns `false`
/// when validation failed and nothing ran, so that `main` can exit with a non-zero status.
fn run(cmd: &Commands, no_color: bool) -> bool {
    match cmd {
        AzureTimeline {
            options,
            common_opt,
        }
        | GwsTimeline {
            options,
            common_opt,
        }
        | AwsCtTimeline {
            options,
            common_opt,
        } => {
            display_logo(common_opt.quiet, no_color, true, false);
            set_rayon_threat_number(options.output_opt.thread_num);

            // Common validation for timeline commands
            if !check_path_exists(
                options.input_opt.filepath.clone(),
                options.input_opt.directory.clone(),
                no_color,
            ) {
                return false;
            }

            if !validate_time_option(&options.input_opt.time_opt, no_color) {
                return false;
            }

            if let Some(output) = &options.output_opt.output
                && !validate_output_paths(
                    output,
                    &options.output_opt.output_types,
                    options.output_opt.clobber,
                    no_color,
                )
            {
                return false;
            }

            if !options.rules.exists() {
                error_msg(
                    no_color,
                    &format!("Rule file or directory does not exist: {:?}", options.rules),
                );
                return false;
            }

            if options.output_opt.raw_output
                && options.output_opt.output.is_some()
                && !options
                    .output_opt
                    .output_types
                    .iter()
                    .any(|f| matches!(f, OutputFormat::Json | OutputFormat::Jsonl))
            {
                error_msg(
                    no_color,
                    "--raw-output option is only available in JSON formats. Please add json or jsonl to -t, --output-type.",
                );
                return false;
            }

            if !validate_min_level(&options.min_level, no_color) {
                return false;
            }

            // Execute appropriate timeline function
            match cmd {
                AzureTimeline { .. } => azure_timeline(options, common_opt),
                GwsTimeline { .. } => gws_timeline(options, common_opt),
                AwsCtTimeline { .. } => aws_timeline(options, common_opt),
                _ => unreachable!(),
            }
        }
        AwsCtSearch {
            options,
            common_opt,
        } => {
            display_logo(common_opt.quiet, no_color, true, false);
            set_rayon_threat_number(options.output_opt.thread_num);

            // Validation for search command
            if !check_path_exists(
                options.input_opt.filepath.clone(),
                options.input_opt.directory.clone(),
                no_color,
            ) {
                return false;
            }

            if !validate_time_option(&options.input_opt.time_opt, no_color) {
                return false;
            }

            if let Some(output) = &options.output_opt.output
                && !validate_output_paths(
                    output,
                    &options.output_opt.output_types,
                    options.output_opt.clobber,
                    no_color,
                )
            {
                return false;
            }

            if options.output_opt.raw_output
                && options.output_opt.output.is_some()
                && !options
                    .output_opt
                    .output_types
                    .iter()
                    .any(|f| matches!(f, OutputFormat::Json | OutputFormat::Jsonl))
            {
                error_msg(
                    no_color,
                    "--raw-output option is only available in JSON formats. Please add json or jsonl to -t, --output-type.",
                );
                return false;
            }

            aws_search(options, common_opt);
        }
        AwsCtMetrics {
            options,
            common_opt,
        } => {
            display_logo(common_opt.quiet, no_color, true, false);
            if !check_path_exists(
                options.input_opt.filepath.clone(),
                options.input_opt.directory.clone(),
                no_color,
            ) {
                return false;
            }

            if !validate_time_option(&options.input_opt.time_opt, no_color) {
                return false;
            }

            if let Some(output) = &options.output
                && !validate_output_paths(output, &options.output_types, options.clobber, no_color)
            {
                return false;
            }

            aws_metrics(options, no_color);
        }
        AwsCtSummary {
            input_opt,
            include_sts,
            output,
            hide_descriptions,
            geo_ip,
            common_opt,
            output_types,
            clobber,
        } => {
            display_logo(common_opt.quiet, no_color, true, false);
            if !check_path_exists(
                input_opt.filepath.clone(),
                input_opt.directory.clone(),
                no_color,
            ) {
                return false;
            }

            if !validate_time_option(&input_opt.time_opt, no_color) {
                return false;
            }

            if !validate_output_paths(output, output_types, *clobber, no_color) {
                return false;
            }

            aws_summary(
                input_opt,
                output,
                no_color,
                include_sts,
                hide_descriptions,
                geo_ip,
                output_types,
                *clobber,
            );
        }
        UpdateRules { common_opt } => {
            display_logo(common_opt.quiet, no_color, true, false);
            start_update_rules(no_color);
        }
    }
    true
}

/// Reject a time range that would silently exclude every event.
fn validate_time_option(time_opt: &TimeOption, no_color: bool) -> bool {
    if let Err(e) = time_opt.validate() {
        error_msg(no_color, &e);
        return false;
    }
    true
}

/// Refuse to overwrite existing output files unless `-C, --clobber` was given.
fn validate_output_paths(
    output: &Path,
    output_types: &[OutputFormat],
    clobber: bool,
    no_color: bool,
) -> bool {
    if clobber {
        return true;
    }
    // Check every file the selected formats would actually write (e.g. <base>.csv,
    // <base>.duckdb), not just the literal -o value, so we never overwrite an existing
    // output — including a DuckDB database — without -C.
    let existing: Vec<_> = resolve_output_paths(output, output_types)
        .into_iter()
        .filter(|path| path.exists())
        .collect();
    if existing.is_empty() {
        return true;
    }
    let names = existing
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    error_msg(
        no_color,
        &format!(
            "The output file already exists: {names}. Please specify a different filename or add the -C, --clobber option to overwrite."
        ),
    );
    false
}

fn validate_min_level(min_level: &str, no_color: bool) -> bool {
    const VALID_LEVELS: &[&str] = &[
        "informational",
        "info",
        "low",
        "medium",
        "med",
        "high",
        "critical",
        "crit",
    ];

    if !VALID_LEVELS.contains(&min_level) {
        error_msg(
            no_color,
            &format!(
                "Invalid minimum level: {min_level}. Valid levels are: informational, low, medium, high, critical."
            ),
        );
        return false;
    }
    true
}

fn print_error_log_info(no_color: bool) {
    let count = errorlog::entry_count();
    if count == 0 {
        return;
    }
    let Some(path) = errorlog::log_path() else {
        return;
    };
    let noun = if count == 1 { "message" } else { "messages" };
    p(Orange.rdg(no_color), "Warnings and errors: ", false);
    p(
        None,
        &format!("{count} {noun} saved to {}\n", path.display()),
        true,
    );
}

fn print_issue_reporting_info(no_color: bool) {
    let messages = [
        (
            "Please report any issues with Suzaku rules to: ",
            "https://github.com/Yamato-Security/suzaku-rules/issues",
        ),
        (
            "Please report any false positives with Sigma rules to: ",
            "https://github.com/SigmaHQ/sigma/issues",
        ),
        (
            "Please submit new Sigma rules with pull requests to: ",
            "https://github.com/SigmaHQ/sigma/pulls",
        ),
    ];

    for (prefix, url) in &messages {
        p(Green.rdg(no_color), prefix, false);
        p(None, url, true);
    }
    println!();
}

// `writeln!(..).ok()` instead of `println!`, which panics when stdout is a closed pipe.
fn display_logo(quiet: bool, no_color: bool, time: bool, help: bool) {
    if !quiet {
        let logo = fs::read_to_string("art/logo.txt").unwrap_or_default();
        p(Green.rdg(no_color), &logo, true);
        writeln!(io::stdout()).ok();
    }

    if time {
        let msg = Local::now().format("%Y/%m/%d %H:%M").to_string();
        p(Green.rdg(no_color), "Start time: ", false);
        p(None, msg.as_str(), true);
    }

    if help {
        let msg = format!("Version: {VERSION} ({RELEASE_NAME})");
        p(None, msg.as_str(), true);
    } else {
        p(Green.rdg(no_color), "Version: ", false);
        p(None, &format!("{VERSION} ({RELEASE_NAME})\n"), false);
    }
    writeln!(io::stdout()).ok();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_args(args: &[&str]) -> bool {
        let args = ["suzaku"].iter().chain(args).chain(&["-q", "-K"]);
        run(&Cli::try_parse_from(args).unwrap().cmd, true)
    }

    const LOG: &str = "test_files/json/test.json";
    const TRANSPOSED: [&str; 4] = [
        "--timeline-start",
        "2024-12-31T00:00:00Z",
        "--timeline-end",
        "2024-01-01T00:00:00Z",
    ];

    #[test]
    fn run_fails_when_the_input_does_not_exist() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("out");
        let out = out.to_str().unwrap();
        for args in [
            vec!["aws-ct-timeline", "-f", "missing.json"],
            vec!["azure-timeline", "-f", "missing.json"],
            vec!["gws-timeline", "-f", "missing.json"],
            vec!["aws-ct-search", "-f", "missing.json", "-k", "a"],
            vec!["aws-ct-metrics", "-f", "missing.json"],
            vec!["aws-ct-summary", "-f", "missing.json", "-o", out],
        ] {
            assert!(!run_args(&args), "{args:?}");
        }
    }

    #[test]
    fn run_fails_when_the_rules_or_the_level_are_invalid() {
        assert!(!run_args(&["aws-ct-timeline", "-f", LOG, "-r", "missing"]));
        assert!(!run_args(&[
            "aws-ct-timeline",
            "-f",
            LOG,
            "-r",
            "src",
            "-m",
            "none"
        ]));
    }

    #[test]
    fn run_fails_when_the_time_range_is_transposed() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("out");
        let out = out.to_str().unwrap();
        for args in [
            vec!["aws-ct-timeline", "-f", LOG, "-r", "src"],
            vec!["aws-ct-search", "-f", LOG, "-k", "a"],
            vec!["aws-ct-metrics", "-f", LOG],
            vec!["aws-ct-summary", "-f", LOG, "-o", out],
        ] {
            let args = [args.as_slice(), &TRANSPOSED].concat();
            assert!(!run_args(&args), "{args:?}");
        }
    }

    // The metrics and summary commands used to find this out only after the whole scan, and then
    // exited with status 0.
    #[test]
    fn run_fails_and_keeps_the_file_when_the_output_exists() {
        let dir = tempfile::tempdir().unwrap();
        let csv = dir.path().join("out.csv");
        fs::write(&csv, "keep").unwrap();
        let out = dir.path().join("out");
        let out = out.to_str().unwrap();
        for command in ["aws-ct-metrics", "aws-ct-summary"] {
            assert!(!run_args(&[command, "-f", LOG, "-o", out]), "{command}");
            assert_eq!(fs::read_to_string(&csv).unwrap(), "keep");
        }
    }

    #[test]
    fn run_succeeds_with_valid_options() {
        assert!(run_args(&["aws-ct-metrics", "-f", LOG]));
    }
}
