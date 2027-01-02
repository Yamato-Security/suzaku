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

use crate::core::rules::load_rules_from_dir;
use crate::core::util::{error_msg, p};
use git2::{ErrorCode, Repository};
use hashbrown::{HashMap, HashSet};
use serde_json::Value;
use std::fs::{self, create_dir};
use std::path::{Path, PathBuf};

use crate::core::color::SuzakuColor::Orange;
use crate::core::log_source::LogSource;
use termcolor::Color;

pub fn start_update_rules(no_color: bool) {
    // エラーが出た場合はインターネット接続がそもそもできないなどの問題点もあるためエラー等の出力は行わない
    let latest_version_data = get_latest_suzaku_version().unwrap_or_default();
    let now_version = &format!("v{}", env!("CARGO_PKG_VERSION"));

    match update_rules(no_color) {
        Ok(output) => {
            if output != "You currently have the latest rules." {
                p(Orange.rdg(no_color), "Rules updated successfully.", true);
            }
        }
        Err(e) => {
            if e.message().is_empty() {
                error_msg(no_color, "Failed to update rules.");
            } else {
                error_msg(no_color, &format!("Failed to update rules. {e:?}  "));
            }
        }
    }

    let split_now_version = &parse_version_components(now_version);
    let split_latest_version =
        &parse_version_components(latest_version_data.as_ref().unwrap_or(now_version));
    if split_latest_version > split_now_version {
        p(
            Orange.rdg(no_color),
            &format!(
                "There is a new version of suzaku: {}",
                latest_version_data.unwrap().replace('\"', "")
            ),
            true,
        );
        p(
            Orange.rdg(no_color),
            "You can download it at https://github.com/Yamato-Security/suzaku/releases",
            true,
        );
    }
    println!();
}

/// Parse a version string such as `v3.2.1` into numeric components for comparison.
fn parse_version_components(version: &str) -> Vec<u32> {
    version
        .replace('"', "")
        .replace("-dev", "")
        .replace('v', "")
        .split('.')
        .filter_map(|x| x.parse::<u32>().ok())
        .collect()
}

/// get latest suzaku version number.
fn get_latest_suzaku_version() -> Result<Option<String>, Box<dyn std::error::Error>> {
    let text = ureq::get("https://api.github.com/repos/Yamato-Security/suzaku/releases/latest")
        .header("User-Agent", "SuzakuUpdateChecker")
        .header("Accept", "application/vnd.github.v3+json")
        .call()?
        .body_mut()
        .read_to_string()?;
    let json_res: Value = serde_json::from_str(&text)?;

    if json_res["tag_name"].is_null() {
        Ok(None)
    } else {
        Ok(Some(json_res["tag_name"].to_string()))
    }
}

/// update rules(suzaku-rules subrepository)
pub fn update_rules(no_color: bool) -> Result<String, git2::Error> {
    let mut result;
    let mut prev_modified_rules: HashSet<String> = HashSet::default();
    let suzaku_repo = Repository::open(Path::new("../.."));
    let rule_path = "./rules";
    let rule_path = Path::new(rule_path);
    let suzaku_rule_repo = Repository::open(rule_path);
    if suzaku_repo.is_err() && suzaku_rule_repo.is_err() {
        p(
            None,
            "Attempting to git clone the suzaku-rules repository into the rules folder.",
            true,
        );
        // execution git clone of suzaku-rules repository when failed open suzaku repository.
        result = clone_rules(rule_path, no_color);
    } else if suzaku_rule_repo.is_ok() {
        // case of exist suzaku-rules repository
        _repo_main_reset_hard(suzaku_rule_repo.as_ref().unwrap())?;
        // case of failed fetching origin/main, git clone is not executed so network error has occurred possibly.
        prev_modified_rules = get_updated_rules(&rule_path.to_path_buf());
        result = pull_repository(&suzaku_rule_repo.unwrap(), no_color);
    } else {
        // case of no exist suzaku-rules repository in rules.
        // execute update because submodule information exists if suzaku repository exists submodule information.

        let rules_path = Path::new("../../rules");
        if !rules_path.exists() {
            create_dir(rules_path).ok();
        }
        let suzaku_repo = suzaku_repo.unwrap();
        let submodules = suzaku_repo.submodules()?;
        let mut is_success_submodule_update = true;
        // submodule rules erase path is hard coding to avoid unintentional remove folder.
        fs::remove_dir_all(".git/.submodule/rules").ok();
        for mut submodule in submodules {
            submodule.update(true, None)?;
            let submodule_repo = submodule.open()?;
            if let Err(e) = pull_repository(&submodule_repo, no_color) {
                error_msg(no_color, &format!("[Alert]Failed submodule update. {e}"));
                is_success_submodule_update = false;
            }
        }
        if is_success_submodule_update {
            result = Ok("Successed submodule update".to_string());
        } else {
            result = Err(git2::Error::from_str(&String::default()));
        }
    }
    if result.is_ok() {
        let updated_modified_rules = get_updated_rules(&rule_path.to_path_buf());
        result = print_diff_modified_rule_dates(prev_modified_rules, updated_modified_rules);
    }
    result
}

/// hard reset in main branch
fn _repo_main_reset_hard(input_repo: &Repository) -> Result<(), git2::Error> {
    // A hard reset silently discards uncommitted edits to tracked rule
    // files. Refuse instead so local rule changes are never lost without
    // the user deciding what to do with them. Untracked files survive a
    // hard reset, so they do not block the update.
    let dirty = git2::Status::INDEX_NEW
        | git2::Status::INDEX_MODIFIED
        | git2::Status::INDEX_DELETED
        | git2::Status::INDEX_RENAMED
        | git2::Status::INDEX_TYPECHANGE
        | git2::Status::WT_MODIFIED
        | git2::Status::WT_DELETED
        | git2::Status::WT_RENAMED
        | git2::Status::WT_TYPECHANGE;
    if input_repo
        .statuses(None)?
        .iter()
        .any(|entry| entry.status().intersects(dirty))
    {
        return Err(git2::Error::from_str(
            "Refusing to update rules: the rules folder has uncommitted local changes. \
             Commit, stash, or discard them first, then run update-rules again.",
        ));
    }
    let branch = input_repo.find_branch("main", git2::BranchType::Local)?;
    let local_head = branch.get().target().ok_or_else(|| {
        git2::Error::from_str("The rules repository main branch has no commit yet")
    })?;
    let object = input_repo.find_object(local_head, None)?;
    match input_repo.reset(&object, git2::ResetType::Hard, None) {
        Ok(()) => Ok(()),
        _ => Err(git2::Error::from_str("Failed reset main branch in rules")),
    }
}

/// Pull(fetch and fast-forward merge) repository to input_repo.
fn pull_repository(input_repo: &Repository, no_color: bool) -> Result<String, git2::Error> {
    match input_repo
        .find_remote("origin")?
        .fetch(&["main"], None, None)
    {
        Ok(it) => it,
        Err(e) => {
            error_msg(no_color, &format!("Failed git fetch to rules folder. {e}"));
            return Err(git2::Error::from_str(&String::default()));
        }
    };
    let fetch_head = input_repo.find_reference("FETCH_HEAD")?;
    let fetch_commit = input_repo.reference_to_annotated_commit(&fetch_head)?;
    let analysis = input_repo.merge_analysis(&[&fetch_commit])?;
    if analysis.0.is_up_to_date() {
        Ok("Already up to date".to_string())
    } else if analysis.0.is_fast_forward() {
        let mut reference = input_repo.find_reference("refs/heads/main")?;
        reference.set_target(fetch_commit.id(), "Fast-Forward")?;
        input_repo.set_head("refs/heads/main")?;
        input_repo.checkout_head(Some(git2::build::CheckoutBuilder::default().force()))?;
        Ok("Finished fast forward merge.".to_string())
    } else if analysis.0.is_normal() {
        error_msg(
            no_color,
            "update-rules option is git Fast-Forward merge only. please check your rules folder.",
        );
        Err(git2::Error::from_str(&String::default()))
    } else {
        Err(git2::Error::from_str(&String::default()))
    }
}

/// git clone でhauyabusa-rules レポジトリをrulesフォルダにgit cloneする関数
fn clone_rules(rules_path: &Path, no_color: bool) -> Result<String, git2::Error> {
    match Repository::clone(
        "https://github.com/Yamato-Security/suzaku-rules.git",
        rules_path,
    ) {
        Ok(_repo) => {
            println!("Finished cloning the suzaku-rules repository.");
            Ok("Finished clone".to_string())
        }
        Err(e) => {
            if e.code() == ErrorCode::Exists {
                error_msg(
                    no_color,
                    "You need to update the rules as the user that you downloaded suzaku with.\n        You can also move or delete the current rules folder to sync to the latest rules.",
                );
            } else {
                error_msg(
                    no_color,
                    "Failed to git clone into the rules folder. Please rename your rules folder name.",
                );
            }
            Err(e)
        }
    }
}

/// Create rules folder files Hashset. Format is "[rule title in yaml]|[filepath]|[filemodified date]|[rule type in yaml]"
fn get_updated_rules(rule_folder_path: &PathBuf) -> HashSet<String> {
    let rulefile_loader = load_rules_from_dir(rule_folder_path, &LogSource::All);

    HashSet::from_iter(rulefile_loader.into_iter().map(|yaml| {
        let yaml_date = yaml.date.unwrap_or("-".to_string());

        format!(
            "{}|{}|{}|{:#?}",
            yaml.logsource.product.unwrap_or("Other".to_string()),
            yaml.title.as_str(),
            yaml.modified.unwrap_or(yaml_date),
            yaml.description
        )
    }))
}

/// print updated rule files.
fn print_diff_modified_rule_dates(
    prev_sets: HashSet<String>,
    updated_sets: HashSet<String>,
) -> Result<String, git2::Error> {
    let diff = updated_sets.into_iter().filter(|k| !prev_sets.contains(k));
    let mut update_count_by_rule_type: HashMap<String, u128> = HashMap::new();
    for diff_key in diff {
        let tmp: Vec<&str> = diff_key.split('|').collect();
        *update_count_by_rule_type
            .entry(tmp[0].to_string())
            .or_insert(0b0) += 1;
        p(None, &format!(" - {} (Modified: {})", tmp[1], tmp[2]), true);
    }
    if !update_count_by_rule_type.is_empty() {
        println!();
    }
    for (key, value) in &update_count_by_rule_type {
        let msg = format!("Updated {key} rules: ");
        p(Some(Color::Rgb(0, 255, 0)), &msg, false);
        p(None, value.to_string().as_str(), true);
    }
    if !&update_count_by_rule_type.is_empty() {
        println!();
        Ok("Rule updated".to_string())
    } else {
        p(
            Some(Color::Rgb(255, 175, 0)),
            "You currently have the latest rules.",
            true,
        );
        Ok("You currently have the latest rules.".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn init_repo_with_commit(branch_name: &str) -> (tempfile::TempDir, Repository) {
        let dir = tempfile::tempdir().unwrap();
        let repo = Repository::init(dir.path()).unwrap();
        {
            let mut config = repo.config().unwrap();
            config.set_str("user.name", "Test").unwrap();
            config.set_str("user.email", "test@example.com").unwrap();
        }
        fs::write(dir.path().join("rule.yml"), "title: original\n").unwrap();
        let mut index = repo.index().unwrap();
        index.add_path(Path::new("rule.yml")).unwrap();
        index.write().unwrap();
        let tree_id = index.write_tree().unwrap();
        {
            let tree = repo.find_tree(tree_id).unwrap();
            let sig = repo.signature().unwrap();
            repo.commit(Some("HEAD"), &sig, &sig, "initial", &tree, &[])
                .unwrap();
        }
        // Normalise the initial branch name regardless of local git config.
        let current = {
            let head = repo.head().unwrap();
            head.shorthand().unwrap().to_string()
        };
        if current != branch_name {
            {
                let mut branch = repo.find_branch(&current, git2::BranchType::Local).unwrap();
                branch.rename(branch_name, true).unwrap();
            }
            repo.set_head(&format!("refs/heads/{branch_name}")).unwrap();
        }
        drop(index);
        (dir, repo)
    }

    #[test]
    fn reset_hard_refuses_to_discard_uncommitted_rule_edits() {
        let (dir, repo) = init_repo_with_commit("main");
        fs::write(dir.path().join("rule.yml"), "title: local edit\n").unwrap();

        let result = _repo_main_reset_hard(&repo);

        assert!(result.is_err(), "dirty tree must be refused, not reset");
        assert_eq!(
            fs::read_to_string(dir.path().join("rule.yml")).unwrap(),
            "title: local edit\n",
            "uncommitted edit must be preserved verbatim"
        );
    }

    #[test]
    fn reset_hard_without_main_branch_errors_instead_of_panicking() {
        let (_dir, repo) = init_repo_with_commit("trunk");

        let result = _repo_main_reset_hard(&repo);

        assert!(result.is_err(), "missing main branch must be an error");
    }

    #[test]
    fn parse_version_components_keeps_components_above_127() {
        assert_eq!(parse_version_components("v3.200.5"), vec![3, 200, 5]);
        assert_eq!(parse_version_components("\"v3.2.1\""), vec![3, 2, 1]);
    }
}
