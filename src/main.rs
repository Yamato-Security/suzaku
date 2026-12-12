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
use option::cli::{Cli, OutputFormat, RELEASE_NAME, VERSION};
use std::ptr::null_mut;
use std::time::Instant;
use std::{env, fs};

mod cmd;
mod core;
mod option;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() == 1
        || args.len() == 2
            && (args.contains(&String::from("-h")) || args.contains(&String::from("--help")))
    {
        display_logo(false, false, false, true);
        Cli::command().print_help().unwrap();
        return;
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
                return;
            }

            if let Some(output) = &options.output_opt.output
                && !options.output_opt.clobber
            {
                // Check every file the selected formats would actually write (e.g. <base>.csv,
                // <base>.duckdb), not just the literal -o value, so we never overwrite an existing
                // output — including a DuckDB database — without -C.
                let existing: Vec<_> =
                    resolve_output_paths(output, &options.output_opt.output_types)
                        .into_iter()
                        .filter(|path| path.exists())
                        .collect();
                if !existing.is_empty() {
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
                    return;
                }
            }

            if !options.rules.exists() {
                error_msg(
                    no_color,
                    &format!("Rule file or directory does not exist: {:?}", options.rules),
                );
                return;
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
                return;
            }

            if !validate_min_level(&options.min_level, no_color) {
                return;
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
                return;
            }

            if let Some(output) = &options.output_opt.output
                && !options.output_opt.clobber
            {
                // Check every file the selected formats would actually write (e.g. <base>.csv,
                // <base>.duckdb), not just the literal -o value, so we never overwrite an existing
                // output — including a DuckDB database — without -C.
                let existing: Vec<_> =
                    resolve_output_paths(output, &options.output_opt.output_types)
                        .into_iter()
                        .filter(|path| path.exists())
                        .collect();
                if !existing.is_empty() {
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
                    return;
                }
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
                return;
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
                return;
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
                return;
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

fn display_logo(quiet: bool, no_color: bool, time: bool, help: bool) {
    if !quiet {
        let logo = fs::read_to_string("art/logo.txt").unwrap_or_default();
        p(Green.rdg(no_color), &logo, true);
        println!();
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
    println!()
}
