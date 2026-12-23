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

use crate::core::log_source::LogSource;
use serde::Deserialize;
use sigma_rust::{CorrelationEngine, Rule, SigmaCorrelationRule, rule_from_yaml};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct Correlations {
    pub engine: CorrelationEngine,
    pub loaded: usize,
    pub ignored: usize,
}

impl Correlations {
    pub fn load(
        path: &Path,
        log: &LogSource,
        ignore_ids: &HashSet<String>,
    ) -> Result<Self, String> {
        let mut rules = Self::default();
        rules.visit(path, log, ignore_ids)?;
        Ok(rules)
    }

    fn visit(
        &mut self,
        path: &Path,
        log: &LogSource,
        ignore_ids: &HashSet<String>,
    ) -> Result<(), String> {
        if path.is_dir() {
            if let Ok(entries) = fs::read_dir(path) {
                for entry in entries.flatten() {
                    self.visit(&entry.path(), log, ignore_ids)?;
                }
            }
        } else if path.extension().is_some_and(|ext| ext == "yml")
            && path.is_file()
            && let Ok(yaml) = fs::read_to_string(path)
            && yaml.contains("correlation")
        {
            self.add_file(&yaml, log, ignore_ids).map_err(|e| {
                format!("Error parsing correlation rule in {}: {e}", path.display())
            })?;
        }
        Ok(())
    }

    // sigma-rust 0.7.4's bulk parser drops bad documents. Use real YAML document
    // boundaries and deserialize the same Sigma types directly so errors survive.
    fn add_file(
        &mut self,
        yaml: &str,
        log: &LogSource,
        ignore_ids: &HashSet<String>,
    ) -> Result<(), String> {
        let docs = yaml_serde::Deserializer::from_str(yaml)
            .enumerate()
            .map(|(i, doc)| {
                yaml_serde::Value::deserialize(doc).map_err(|e| format!("document {}: {e}", i + 1))
            })
            .collect::<Result<Vec<_>, _>>()?;
        // A comment or description mentioning correlations is not a correlation rule.
        if !docs.iter().any(|doc| doc.get("correlation").is_some()) {
            return Ok(());
        }
        let mut correlations = Vec::new();
        let mut bases = Vec::new();
        for (i, doc) in docs.into_iter().enumerate() {
            if doc.is_null() {
                continue;
            }
            let error = |e| format!("document {}: {e}", i + 1);
            if doc.get("correlation").is_some() {
                let rule: SigmaCorrelationRule = yaml_serde::from_value(doc).map_err(error)?;
                if is_ignored(rule.id.as_deref(), ignore_ids) {
                    self.ignored += 1;
                    continue;
                }
                CorrelationEngine::parse_timespan(&rule.correlation.timespan)
                    .map_err(|e| format!("document {} ({}): {e}", i + 1, rule.title))?;
                correlations.push(rule);
            } else {
                let base: Rule = yaml_serde::from_value(doc).map_err(error)?;
                if is_ignored(base.id.as_deref(), ignore_ids) {
                    self.ignored += 1;
                    return Ok(());
                }
                if !base
                    .logsource
                    .service
                    .as_deref()
                    .is_some_and(|service| log.supported_services().contains(&service))
                {
                    return Ok(());
                }
                bases.push(base);
            }
        }
        if correlations.is_empty() {
            return Ok(());
        }
        // Suzaku bundles each correlation and its bases in the same file. In
        // particular, zero bases loaded out of zero is not a runnable rule.
        for rule in &correlations {
            if rule.correlation.rules.is_empty() {
                return Err(format!("{} has no base rule references", rule.title));
            }
            for label in &rule.correlation.rules {
                if !bases.iter().any(|base| {
                    base.id.as_ref() == Some(label)
                        || base.name.as_ref() == Some(label)
                        || &base.title == label
                }) {
                    return Err(format!(
                        "{} references a missing base rule: {label}",
                        rule.title
                    ));
                }
            }
        }
        for base in bases {
            let key = base
                .id
                .as_ref()
                .or(base.name.as_ref())
                .unwrap_or(&base.title);
            self.engine.add_base_rule(key.clone(), base);
        }
        for rule in correlations {
            self.engine.add_correlation_rule(rule);
            self.loaded += 1;
        }
        Ok(())
    }
}

pub fn load_rules_from_dir(path: &PathBuf, log: &LogSource) -> Vec<Rule> {
    let mut rules = Vec::new();
    if path.is_file() {
        if let Ok(contents) = fs::read_to_string(path)
            && let Ok(rule) = rule_from_yaml(&contents)
            && let Some(service) = &rule.logsource.service
            && log.supported_services().contains(&service.as_str())
        {
            rules.push(rule);
        }
        return rules;
    }
    load_rules_recursive(path, &mut rules, log);
    rules
}

fn load_rules_recursive(directory: &PathBuf, rules: &mut Vec<Rule>, log: &LogSource) {
    if let Ok(entries) = fs::read_dir(directory) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("yml") {
                if let Ok(contents) = fs::read_to_string(&path)
                    && let Ok(rule) = rule_from_yaml(&contents)
                    && let Some(service) = &rule.logsource.service
                    && log.supported_services().contains(&service.as_str())
                {
                    rules.push(rule);
                }
            } else if path.is_dir() {
                load_rules_recursive(&path, rules, log);
            }
        }
    }
}

/// Path to the ignore-list file for a log source, resolved relative to the rules directory
/// (its parent when a single rule file is passed): `<rules-dir>/config/<log>_ignore_rule_list.txt`.
pub fn ignore_rule_list_path(rules_path: &Path, log: &LogSource) -> PathBuf {
    let base = if rules_path.is_dir() {
        rules_path.to_path_buf()
    } else {
        rules_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default()
    };
    base.join("config").join(log.ignore_rule_list_filename())
}

/// Read a set of rule UUIDs to skip from an ignore-list file. Format: one UUID per line;
/// blank lines and lines starting with `#` are ignored; an inline `# comment` after the
/// UUID is allowed. Returns an empty set if the file does not exist.
pub fn load_ignore_rule_ids(path: &Path) -> HashSet<String> {
    let mut ids = HashSet::new();
    if let Ok(contents) = fs::read_to_string(path) {
        for line in contents.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(id) = line
                .split('#')
                .next()
                .and_then(|s| s.split_whitespace().next())
            {
                ids.insert(id.to_string());
            }
        }
    }
    ids
}

/// True if `id` is present in the ignore set. Rules without an id are never ignored.
pub fn is_ignored(id: Option<&str>, ignore_ids: &HashSet<String>) -> bool {
    id.map(|id| ignore_ids.contains(id)).unwrap_or(false)
}

/// Drop any rule whose `id` is in `ignore_ids`. Rules without an `id` are kept.
pub fn filter_ignored_rules(rules: Vec<Rule>, ignore_ids: &HashSet<String>) -> Vec<Rule> {
    if ignore_ids.is_empty() {
        return rules;
    }
    rules
        .into_iter()
        .filter(|rule| !is_ignored(rule.id.as_deref(), ignore_ids))
        .collect()
}

fn level_to_int(level: &str) -> u8 {
    match level.to_lowercase().as_str() {
        "info" | "informational" => 1,
        "low" => 2,
        "med" | "medium" => 3,
        "high" => 4,
        "crit" | "critical" => 5,
        _ => 0,
    }
}

pub fn filter_rules_by_level<'a>(rules: &'a [Rule], min_level: &'a str) -> Vec<&'a Rule> {
    let min = level_to_int(min_level);
    rules
        .iter()
        .filter(|rule| {
            rule.level
                .as_ref()
                .map(|lvl| level_to_int(&format!("{lvl:?}")) >= min)
                .unwrap_or(false)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use sigma_rust::Rule;
    use std::fs;
    use std::path::PathBuf;
    use tempfile::TempDir;

    fn make_rule_with_level(level: Option<&str>) -> Rule {
        let yaml = format!(
            r#"
            title: Test Rule
            id: test_rule
            description: A test rule for filtering by level
            level: {}
            logsource:
              product: test
            detection:
              selection:
                field: value
              condition: selection
            "#,
            level.unwrap_or("informational")
        );
        rule_from_yaml(&yaml).unwrap()
    }

    fn create_test_rule_yaml() -> String {
        r#"
title: Test Rule
id: test-rule-001
description: A test rule for unit testing
level: medium
logsource:
  product: aws
  service: cloudtrail
detection:
  selection:
    EventID: 1
    Image: "*.exe"
  condition: selection
"#
        .to_string()
    }

    #[test]
    fn test_load_rules_from_single_file() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test_rule.yml");

        fs::write(&file_path, create_test_rule_yaml()).unwrap();

        let rules = load_rules_from_dir(&file_path, &LogSource::All);

        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].title.as_str(), "Test Rule");
    }

    #[test]
    fn test_load_rules_from_directory() {
        let temp_dir = TempDir::new().unwrap();
        let dir_path = temp_dir.path().to_path_buf();

        // Create multiple rule files
        fs::write(dir_path.join("rule1.yml"), create_test_rule_yaml()).unwrap();
        fs::write(dir_path.join("rule2.yml"), create_test_rule_yaml()).unwrap();
        fs::write(dir_path.join("not_a_rule.txt"), "not a yaml file").unwrap();

        let rules = load_rules_from_dir(&dir_path, &LogSource::All);

        assert_eq!(rules.len(), 2);
    }

    #[test]
    fn test_load_rules_from_nested_directory() {
        let temp_dir = TempDir::new().unwrap();
        let dir_path = temp_dir.path().to_path_buf();
        let sub_dir = dir_path.join("subdir");

        fs::create_dir(&sub_dir).unwrap();
        fs::write(dir_path.join("rule1.yml"), create_test_rule_yaml()).unwrap();
        fs::write(sub_dir.join("rule2.yml"), create_test_rule_yaml()).unwrap();

        let rules = load_rules_from_dir(&dir_path, &LogSource::All);

        assert_eq!(rules.len(), 2);
    }

    #[test]
    fn test_load_rules_from_nonexistent_path() {
        let nonexistent_path = PathBuf::from("/nonexistent/path");

        let rules = load_rules_from_dir(&nonexistent_path, &LogSource::All);

        assert_eq!(rules.len(), 0);
    }

    #[test]
    fn test_load_rules_ignores_non_yml_files() {
        let temp_dir = TempDir::new().unwrap();
        let dir_path = temp_dir.path().to_path_buf();

        fs::write(dir_path.join("rule.yml"), create_test_rule_yaml()).unwrap();
        fs::write(dir_path.join("rule.yaml"), create_test_rule_yaml()).unwrap(); // .yaml extension
        fs::write(dir_path.join("rule.txt"), create_test_rule_yaml()).unwrap();
        fs::write(dir_path.join("rule.json"), "{}").unwrap();

        let rules = load_rules_from_dir(&dir_path, &LogSource::All);

        assert_eq!(rules.len(), 1); // Only .yml file should be loaded
    }

    fn make_rule_with_id(id: &str) -> Rule {
        let yaml = format!(
            r#"
            title: Test Rule
            id: {id}
            level: medium
            logsource:
              product: aws
              service: cloudtrail
            detection:
              selection:
                field: value
              condition: selection
            "#
        );
        rule_from_yaml(&yaml).unwrap()
    }

    #[test]
    fn test_load_ignore_rule_ids_parses_and_skips_comments() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("aws_ignore_rule_list.txt");
        fs::write(
            &file_path,
            "# header comment\n\
             07330162-dba1-4746-8121-a9647d49d297 # some rule -- superseded\n\
             \n\
             2070cb71-0958-4504-906f-f8d4163d7505\n\
             # trailing comment line\n",
        )
        .unwrap();

        let ids = load_ignore_rule_ids(&file_path);
        assert_eq!(ids.len(), 2);
        assert!(ids.contains("07330162-dba1-4746-8121-a9647d49d297"));
        assert!(ids.contains("2070cb71-0958-4504-906f-f8d4163d7505"));
    }

    #[test]
    fn test_load_ignore_rule_ids_missing_file_is_empty() {
        let ids = load_ignore_rule_ids(&PathBuf::from("/nonexistent/ignore.txt"));
        assert!(ids.is_empty());
    }

    #[test]
    fn test_filter_ignored_rules() {
        let rules = vec![
            make_rule_with_id("keep-1"),
            make_rule_with_id("drop-me"),
            make_rule_with_id("keep-2"),
        ];
        let ignore: HashSet<String> = ["drop-me".to_string()].into_iter().collect();

        let filtered = filter_ignored_rules(rules, &ignore);
        assert_eq!(filtered.len(), 2);
        assert!(filtered.iter().all(|r| r.id.as_deref() != Some("drop-me")));
    }

    #[test]
    fn test_is_ignored() {
        let ignore: HashSet<String> = ["drop-me".to_string()].into_iter().collect();
        assert!(is_ignored(Some("drop-me"), &ignore));
        assert!(!is_ignored(Some("keep-me"), &ignore));
        assert!(!is_ignored(None, &ignore)); // rules without an id are never ignored
    }

    #[test]
    fn test_filter_ignored_rules_empty_set_is_noop() {
        let rules = vec![make_rule_with_id("a"), make_rule_with_id("b")];
        let filtered = filter_ignored_rules(rules, &HashSet::new());
        assert_eq!(filtered.len(), 2);
    }

    #[test]
    fn test_ignore_rule_list_path_for_dir() {
        let temp_dir = TempDir::new().unwrap();
        let path = ignore_rule_list_path(temp_dir.path(), &LogSource::Aws);
        assert!(path.ends_with("config/aws_ignore_rule_list.txt"));
    }

    #[test]
    fn test_filter_rules_by_level() {
        let rules = vec![
            make_rule_with_level(Some("informational")),
            make_rule_with_level(Some("low")),
            make_rule_with_level(Some("medium")),
            make_rule_with_level(Some("high")),
            make_rule_with_level(Some("critical")),
        ];

        let filtered = filter_rules_by_level(&rules, "informational");
        assert_eq!(filtered.len(), 5);

        let filtered = filter_rules_by_level(&rules, "medium");
        assert_eq!(filtered.len(), 3);

        let filtered = filter_rules_by_level(&rules, "critical");
        assert_eq!(filtered.len(), 1);
    }
}
