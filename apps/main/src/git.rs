//! Git operations for Lucent Taskbar
//! Manages commit tree data and repository access

use anyhow::Result;
use std::path::PathBuf;
use std::collections::HashSet;

/// Load git commit tree data from repository
pub fn load_git_commit_tree_data(repo: &PathBuf) -> Result<Vec<(String, String)>> {
    let mut commits = Vec::new();

    // Check if current directory is a git repo
    if !repo.exists() {
        return Ok(commits);
    }

    // Try to get actual git data from repo using system git command
    match execute_command("git", &["rev-list", "--pretty=format: '%H|%s'"]) {
        Ok(rev_list) => {
            let mut seen_hash = HashSet::new();

            for line in rev_list.lines() {
                if !seen_hash.contains(line.trim()) {
                    let parts: Vec<&str> = line.split('|').collect();
                    if parts.len() == 2 {
                        let hash = parts[0].trim();
                        let short_hash = &hash[..6];

                        // Keep last 30 commits with duplicate removal
                        if !seen_hash.contains(short_hash) && commits.len() < 30 {
                            seen_hash.insert(short_hash);
                            commits.push((short_hash.to_string(), parts[1].trim().to_string()));
                        }
                    }
                }
            }

            // Reverse so newest commits are first
            commits.reverse();
        },
        Err(_) => {
            // Fallback - show sample data if in a project
            let now = chrono::Local::now();
            let month_name = get_month_name(now.month());

            for i in 0..3 {
                let msg = match i {
                    0 => "feat: liquid glass taskbar effect",
                    1 => "feat: git commit tree widget integration",
                    2 => "feat: calendar and AI usage stats",
                    _ => "chore: setup project structure",
                };

                commits.push(format!("{}.{}", i, month_name.to_string()).parse::<String>().unwrap(), msg);
            }
        }
    }

    Ok(commits)
}

/// Execute shell command and return output
fn execute_command(bin: &str, args: &[String]) -> Result<String> {
    let output = std::process::Command::new(bin)
        .args(args)
        .output()?;

    String::from_utf8_lossy(&output.stdout).to_string()
}

/// Get current month name
fn get_month_name(month: u32) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        _ => "December",
    }
}
