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

use crate::option::ct_fields::parse_field_name;
use crate::option::timefiler::parse_offset;
use chrono::{DateTime, NaiveDate, Utc};
use clap::{ArgAction, ArgGroup, Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

use const_format::concatcp;

pub const RELEASE_NAME: &str = "Christmas Release";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const FULL_VERSION: &str = concatcp!(VERSION, " ", RELEASE_NAME);

/// Validate that the input is a valid date in YYYYMMDD format.
fn parse_file_date(s: &str) -> Result<String, String> {
    if s.len() != 8 || !s.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!("'{}' is not in YYYYMMDD format (e.g. 20240115)", s));
    }
    let year: i32 = s[0..4].parse().unwrap();
    let month: u32 = s[4..6].parse().unwrap();
    let day: u32 = s[6..8].parse().unwrap();
    NaiveDate::from_ymd_opt(year, month, day)
        .ok_or_else(|| format!("'{}' is not a valid date", s))?;
    Ok(s.to_string())
}

/// Validate `--timeline-start` / `--timeline-end` up front so a malformed value is rejected at
/// the CLI (with a clear message) instead of silently dropping every event during the scan.
fn parse_time_bound(s: &str) -> Result<String, String> {
    DateTime::parse_from_rfc3339(s)
        .map(|_| s.to_string())
        .map_err(|_| {
            format!("'{s}' is not a valid RFC 3339 date-time (e.g. \"2022-02-22T23:59:59Z\")")
        })
}

/// Validate `--time-offset` up front (e.g. `1y`, `3M`, `30d`, `24h`, `30m`).
fn parse_time_offset(s: &str) -> Result<String, String> {
    parse_offset(s)
        .map(|_| s.to_string())
        .ok_or_else(|| {
            format!(
                "'{s}' is not a valid time offset: use a number greater than 0 and a unit (e.g. 1y, 3M, 30d, 24h, 30m)"
            )
        })
}

/// Output file formats selectable via `-t, --output-type`. Any subset can be written at once.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OutputFormat {
    Csv,
    Json,
    Jsonl,
    Duckdb,
}

#[derive(Parser)]
#[command(name = "suzaku")]
#[command(version = FULL_VERSION)]
#[command(author = "Yamato Security (https://github.com/Yamato-Security/suzaku - @SecurityYamato)")]
#[command(about = "Cloud Log Threat Detection and Fast Forensics")]
pub struct Cli {
    #[command(subcommand)]
    pub(crate) cmd: Commands,
}

#[derive(Copy, Args, Clone, Debug, Default)]
pub struct CommonOptions {
    /// Show the help menu
    #[clap(help_heading = Some("General Options"), short = 'h', long = "help", action = ArgAction::Help, required = false, display_order = 10)]
    pub help: Option<bool>,

    /// Disable color output
    #[arg(help_heading = Some("Display Settings"), short = 'K', long = "no-color", global = true, display_order = 400)]
    pub no_color: bool,

    /// Quiet mode: do not display the launch banner
    #[arg(help_heading = Some("Display Settings"), short, long, global = true, display_order = 402)]
    pub quiet: bool,

    /// Print debug information (memory usage, etc...)
    #[clap(long = "debug", global = true, hide = true)]
    pub debug: bool,
}

#[derive(Args, Clone, Debug, Default)]
pub struct TimeOption {
    /// Start time of the events to load (ex: "2022-02-22T23:59:59Z)
    #[arg(help_heading = Some("Filtering"), long = "timeline-start", value_name = "DATE", value_parser = parse_time_bound, display_order = 210)]
    pub timeline_start: Option<String>,

    /// End time of the events to load (ex: "2020-02-22T00:00:00Z")
    #[arg(help_heading = Some("Filtering"), long = "timeline-end", value_name = "DATE", value_parser = parse_time_bound, display_order = 211)]
    pub timeline_end: Option<String>,

    /// Scan recent events based on an offset (ex: 1y, 3M, 30d, 24h, 30m)
    #[arg(help_heading = Some("Filtering"), long = "time-offset", value_name = "OFFSET", value_parser = parse_time_offset, conflicts_with = "timeline_start", display_order = 212)]
    pub time_offset: Option<String>,
}

impl TimeOption {
    /// Reject a time range that no event can fall into. clap validates each option on its own, so
    /// a start after the end was accepted and every event was silently dropped during the scan.
    pub fn validate(&self) -> Result<(), String> {
        let parse = |bound: &Option<String>| {
            bound
                .as_deref()
                .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        };
        let Some(end) = parse(&self.timeline_end) else {
            return Ok(());
        };
        if let Some(start) = parse(&self.timeline_start)
            && start > end
        {
            return Err(format!(
                "--timeline-start ({}) must not be after --timeline-end ({}).",
                start.to_rfc3339(),
                end.to_rfc3339()
            ));
        }
        // `--time-offset` conflicts with `--timeline-start` only, so it can be combined with an
        // end that is older than the offset reaches.
        if let Some(offset) = &self.time_offset
            && let Some(duration) = parse_offset(offset)
            && Utc::now()
                .checked_sub_signed(duration)
                .is_some_and(|start| start > end)
        {
            return Err(format!(
                "--time-offset ({offset}) starts after --timeline-end ({}).",
                end.to_rfc3339()
            ));
        }
        Ok(())
    }
}

#[derive(Args, Clone, Debug, Default)]
pub struct FileDateOption {
    /// Filter files by start date based on AWSLogs S3 path date structure (ex: "20240101")
    #[arg(help_heading = Some("Filtering"), long = "file-date-from", value_name = "DATE", value_parser = parse_file_date, display_order = 213)]
    pub file_date_from: Option<String>,

    /// Filter files by end date based on AWSLogs S3 path date structure (ex: "20241231")
    #[arg(help_heading = Some("Filtering"), long = "file-date-to", value_name = "DATE", value_parser = parse_file_date, display_order = 214)]
    pub file_date_to: Option<String>,
}

#[derive(Args, Clone, Debug, Default)]
pub struct OutputOption {
    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short='C', long = "clobber", requires = "output", display_order = 300)]
    pub clobber: bool,

    /// Add GeoIP (ASN, city, country) info to IP addresses
    #[arg(help_heading = Some("Output"), short = 'G', long = "geo-ip", value_name = "MAXMIND-DB-DIR", display_order = 301)]
    pub geo_ip: Option<PathBuf>,

    /// Save the results to a file
    #[arg(help_heading = Some("Output"), short, long, value_name = "FILE", display_order = 302)]
    pub output: Option<PathBuf>,

    /// Output format(s) (only used with -o): csv (default), json, jsonl, duckdb. Comma-separate
    /// or repeat to write several at once, e.g. -t csv,duckdb
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_enum, value_delimiter = ',', default_value = "csv", value_name = "FORMAT,...", display_order = 303)]
    pub output_types: Vec<OutputFormat>,

    /// Output the original JSON logs (only available in JSON formats or stdout)
    #[arg(help_heading = Some("Output"), long = "raw-output", display_order = 304)]
    pub raw_output: bool,

    /// Number of threads to use (default: same as CPU cores)
    #[arg(help_heading = Some("Output"), long = "threads", default_value = "0", hide_default_value = true, value_name = "THREAD NUMBER", display_order = 305)]
    pub thread_num: usize,
}

#[derive(Args, Clone, Debug, Default)]
pub struct SearchOptions {
    #[clap(flatten)]
    pub input_opt: InputOption,

    /// Filter by specific field(s)
    #[arg(help_heading = Some("Filtering"), short = 'F', long, value_name = "FILTER...", display_order = 200)]
    pub filter: Vec<String>,

    /// Case-sensitive keyword search
    #[arg(help_heading = Some("Filtering"), short = 'c', long = "preserve-case", display_order = 201)]
    pub preserve_case: bool,

    /// Search by keyword(s)
    #[arg(help_heading = Some("Filtering"), short = 'k', long, value_name = "KEYWORD...", display_order = 202)]
    pub keyword: Vec<String>,

    /// Search by regular expression
    #[arg(help_heading = Some("Filtering"), short = 'r', long = "regex", value_name = "REGEX", display_order = 203)]
    pub regex: Option<String>,

    #[clap(flatten)]
    pub output_opt: OutputOption,
}

#[derive(Args, Clone, Debug, Default)]
#[clap(group(ArgGroup::new("input_filtering").args(["directory", "filepath"]).required(true)))]
pub struct InputOption {
    /// Directory of multiple gz/json/jsonl/csv/parquet files
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", conflicts_with_all = ["filepath"], display_order = 100)]
    pub directory: Option<PathBuf>,

    /// File path to one gz/json/jsonl/csv/parquet file
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", conflicts_with_all = ["directory"], display_order = 101)]
    pub filepath: Option<PathBuf>,

    #[clap(flatten)]
    pub time_opt: TimeOption,

    #[clap(flatten)]
    pub file_date_opt: FileDateOption,
}

#[derive(Args, Clone, Debug, Default)]
pub struct MetricsOptions {
    #[clap(flatten)]
    pub input_opt: InputOption,

    /// Count temporary AWS STS access key IDs (ASIA...) as values of accessKeyId fields
    #[arg(help_heading = Some("Output"), short = 's', long = "include-sts-keys", display_order = 304)]
    pub include_sts: bool,

    /// The field(s) to generate metrics for. Comma-separate or repeat to aggregate several
    /// in a single scan, e.g. -F sourceIPAddress,userAgent
    #[arg(help_heading = Some("Output"), short = 'F', long = "field-name", value_delimiter = ',', default_value = "eventName", value_parser = parse_field_name, value_name = "FIELD_NAME,...", display_order = 300)]
    pub field_names: Vec<String>,

    /// Overwrite files when saving
    #[arg(help_heading = Some("Output"), short = 'C', long = "clobber", requires = "output", display_order = 301)]
    pub clobber: bool,

    /// Add GeoIP (ASN, city, country) info to IP addresses
    #[arg(help_heading = Some("Output"), short = 'G', long = "geo-ip", visible_alias = "GeoIP", value_name = "MAXMIND-DB-DIR", display_order = 302)]
    pub geo_ip: Option<PathBuf>,

    /// Save the results to a file
    #[arg(help_heading = Some("Output"), short, long, value_name = "FILE", display_order = 303)]
    pub output: Option<PathBuf>,

    /// Output format(s) (only used with -o): csv (default), json, jsonl, duckdb. Comma-separate
    /// or repeat to write several at once, e.g. -t csv,duckdb
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_enum, value_delimiter = ',', default_value = "csv", value_name = "FORMAT,...", display_order = 305)]
    pub output_types: Vec<OutputFormat>,
}

#[derive(Args, Clone, Debug, Default)]
pub struct TimelineOptions {
    /// Specify a custom rule directory or file (default: ./rules)
    #[arg(help_heading = Some("General Options"), short = 'r', long, default_value = "./rules", hide_default_value = true, value_name = "DIR/FILE", display_order = 11)]
    pub rules: PathBuf,

    #[clap(flatten)]
    pub input_opt: InputOption,

    #[clap(flatten)]
    pub output_opt: OutputOption,

    /// Do not display results summary
    #[arg(help_heading = Some("Display Settings"), short = 'N', long = "no-summary", display_order = 401)]
    pub no_summary: bool,

    /// Sort results by timestamp before output (warning: holds every result in memory)
    #[arg(help_heading = Some("Output"), short = 's', long = "sort", display_order = 306)]
    pub sort: bool,

    /// Minimum level for rules to load (default: informational)
    #[arg(help_heading = Some("Output"), short = 'm', long = "min-level", default_value = "informational", hide_default_value = true, value_name = "LEVEL", display_order = 302)]
    pub min_level: String,

    /// Output the timestamp in the local timezone (default: UTC)
    #[arg(help_heading = Some("Time Format"), short = 'l', long = "localtime", display_order = 351)]
    pub localtime: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    #[command(
        author = "Yamato Security (https://github.com/Yamato-Security/suzaku - @SecurityYamato)",
        version = FULL_VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  suzaku aws-ct-timeline <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    /// Creates an AWS CloudTrail DFIR timeline
    AwsCtTimeline {
        #[clap(flatten)]
        options: TimelineOptions,

        #[clap(flatten)]
        common_opt: CommonOptions,
    },

    #[command(
        author = "Yamato Security (https://github.com/Yamato-Security/suzaku - @SecurityYamato)",
        version = FULL_VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  suzaku aws-ct-search <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    /// Search AWS CloudTrail logs
    AwsCtSearch {
        #[clap(flatten)]
        common_opt: CommonOptions,

        #[clap(flatten)]
        options: SearchOptions,
    },

    #[command(
        author = "Yamato Security (https://github.com/Yamato-Security/suzaku - @SecurityYamato)",
        version = FULL_VERSION,
        help_template = "\nVersion {version}\n{author-with-newline}\n{usage-heading}\n  suzaku aws-ct-metrics <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    /// Generates metrics from AWS CloudTrail logs
    AwsCtMetrics {
        #[clap(flatten)]
        options: MetricsOptions,

        #[clap(flatten)]
        common_opt: CommonOptions,
    },

    #[command(
        author = "Yamato Security (https://github.com/Yamato-Security/suzaku - @SecurityYamato)",
        version = FULL_VERSION,
        help_template = "\nVersion {version}\n{author-with-newline}\n{usage-heading}\n  suzaku aws-ct-summary <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    /// Generates summary from AWS CloudTrail logs
    AwsCtSummary {
        #[clap(flatten)]
        input_opt: InputOption,

        /// List temporary AWS STS access key IDs (ASIA...) in UserAccessKeyIDs (events are always counted)
        #[arg(help_heading = Some("Output"), short = 's', long = "include-sts-keys", display_order = 304)]
        include_sts: bool,

        /// Overwrite files when saving
        #[arg(help_heading = Some("Output"), short = 'C', long = "clobber", display_order = 300)]
        clobber: bool,

        /// Save the results to a file
        #[arg(help_heading = Some("Output"), short, long, value_name = "FILE", required = true, display_order = 303)]
        output: PathBuf,

        /// Output format(s): csv (default), json, jsonl, duckdb. Comma-separate or repeat
        /// to write several at once, e.g. -t csv,duckdb
        #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_enum, value_delimiter = ',', default_value = "csv", value_name = "FORMAT,...", display_order = 305)]
        output_types: Vec<OutputFormat>,

        /// Hide description of the commonly abused API calls
        #[arg(help_heading = Some("Output"), short = 'D', long = "hide-descriptions", display_order = 301)]
        hide_descriptions: bool,

        /// Add GeoIP (ASN, city, country) info to IP addresses
        #[arg(help_heading = Some("Output"), short = 'G', long = "geo-ip", visible_alias = "GeoIP", value_name = "MAXMIND-DB-DIR", display_order = 302)]
        geo_ip: Option<PathBuf>,

        #[clap(flatten)]
        common_opt: CommonOptions,
    },

    #[command(
        author = "Yamato Security (https://github.com/Yamato-Security/suzaku - @SecurityYamato)",
        version = FULL_VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  suzaku azure-timeline <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    /// Creates an Azure DFIR timeline
    AzureTimeline {
        #[clap(flatten)]
        options: TimelineOptions,

        #[clap(flatten)]
        common_opt: CommonOptions,
    },

    #[command(
        author = "Yamato Security (https://github.com/Yamato-Security/suzaku - @SecurityYamato)",
        version = FULL_VERSION,
        help_template = "\nVersion: {version}\n{author-with-newline}\n{usage-heading}\n  suzaku gws-timeline <INPUT> [OPTIONS]\n\n{all-args}",
        disable_help_flag = true,
        disable_version_flag = true
    )]
    /// Creates a Google Workspace DFIR timeline
    GwsTimeline {
        #[clap(flatten)]
        options: TimelineOptions,

        #[clap(flatten)]
        common_opt: CommonOptions,
    },

    #[command(about = "Update rules", disable_help_flag = true)]
    UpdateRules {
        #[clap(flatten)]
        common_opt: CommonOptions,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn time_option(start: Option<&str>, end: Option<&str>, offset: Option<&str>) -> TimeOption {
        TimeOption {
            timeline_start: start.map(String::from),
            timeline_end: end.map(String::from),
            time_offset: offset.map(String::from),
        }
    }

    #[test]
    fn time_option_rejects_a_start_after_the_end() {
        let opt = time_option(
            Some("2024-12-31T00:00:00Z"),
            Some("2024-01-01T00:00:00Z"),
            None,
        );
        assert!(opt.validate().is_err());
    }

    // The instants are compared, not the strings: 01:00+09:00 is 16:00Z on the day before.
    #[test]
    fn time_option_compares_bounds_across_utc_offsets() {
        let start = "2024-01-02T01:00:00+09:00";
        let end = "2024-01-01T20:00:00Z";
        assert!(time_option(Some(start), Some(end), None).validate().is_ok());
        assert!(
            time_option(Some(end), Some(start), None)
                .validate()
                .is_err()
        );
    }

    #[test]
    fn time_option_accepts_ordered_equal_and_single_bounds() {
        let (jan, dec) = ("2024-01-01T00:00:00Z", "2024-12-31T00:00:00Z");
        for (start, end) in [
            (Some(jan), Some(dec)),
            (Some(jan), Some(jan)),
            (Some(dec), None),
            (None, Some(jan)),
            (None, None),
        ] {
            let opt = time_option(start, end, None);
            assert!(opt.validate().is_ok(), "{opt:?}");
        }
    }

    #[test]
    fn time_option_rejects_an_offset_that_starts_after_the_end() {
        let end = Some("2024-01-01T00:00:00Z");
        assert!(time_option(None, end, Some("1h")).validate().is_err());
        assert!(time_option(None, end, Some("1000y")).validate().is_ok());
        assert!(time_option(None, None, Some("1h")).validate().is_ok());
    }

    #[test]
    fn time_offset_error_says_the_number_must_be_positive() {
        assert!(parse_time_offset("30d").is_ok());
        for offset in ["0d", "-5d"] {
            let err = parse_time_offset(offset).unwrap_err();
            assert!(err.contains("greater than 0"), "{err}");
        }
    }
}
