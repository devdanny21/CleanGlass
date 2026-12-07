//! State management for Lucent Taskbar
//! Handles all state-related operations and window communication

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use tauri::{AppHandle, WindowId};

use crate::App as TaskbarApp;

/// Main state struct for the taskbar application
pub struct State {
    /// Pinned app list with icons and shortcuts
    pub pinned: RefCell<HashMap<String, PinApp>>,
    /// Open applications with preview data
    pub open_apps: RefCell<Vec<OpenApp>>,
    /// System tray (minimize/restore buttons)
    pub system_tray: RefCell<SystemTrayItems>,
    /// Git commit tree widget state
    pub git_commit_tree: RefCell<Vec<(String, String)>>,
    /// Calendar widget (current month/year)
    pub calendar_month: RefCell<u32>,
    /// AI usage statistics
    pub ai_usage_stats: RefCell<AiUsageStats>,
    /// System controls (volume, power, etc.)
    pub system_controls: RefCell<SystemControls>,
}

/// Pin app - a pinned application in the taskbar
#[derive(Debug, Clone)]
pub struct PinApp {
    pub label: String,
    pub id: Option<String>,
    pub icon_data: Vec<u8>,
    pub accelerator: Option<String>,
}

/// Open app with preview information
#[derive(Debug, Clone)]
pub struct OpenApp {
    pub label: String,
    pub window_id: Rc<RefCell<Option<usize>>>,
    pub thumbnail_data: Vec<u8>, // Preview thumbnail data
}

/// System tray items (minimize/restore buttons)
#[derive(Debug, Clone)]
pub struct SystemTrayItems {
    pub minimize_item: tauri::menu::MenuItem,
    pub restore_item: tauri::menu::MenuItem,
    pub hide_item: tauri::menu::MenuItem,
}

/// AI usage statistics from Lucent dashboard
#[derive(Debug, Clone)]
pub struct AiUsageStats {
    pub total_tokens: u64,
    pub model_distribution: HashMap<String, u64>,
    pub average_response_time_ms: f64,
    pub usage_trend: f64, // Percentage change this month
}

/// System controls widget state
#[derive(Debug, Clone)]
pub struct SystemControls {
    pub volume_level: u8,
    pub muted: bool,
    pub power_button_visible: bool,
    pub calendar_today: u32,
    pub calendar_year: u32,
}

/// Initialize the app state with all features configured
impl State {
    /// Create a new state instance
    pub fn new() -> Self {
        let mut pinned = RefCell::new(HashMap::new());

        // Add sample apps from Lucent dashboard - expandable to user's preferred apps
        pinned.borrow_mut().insert("VS Code".to_string(), PinApp {
            label: "Visual Studio Code".to_string(),
            id: None,
            icon_data: vec![0; 32],
            accelerator: None,
        });

        pinned.borrow_mut().insert("Chrome".to_string(), PinApp {
            label: "Google Chrome".to_string(),
            id: None,
            icon_data: vec![0; 32],
            accelerator: None,
        });

        // Initialize system tray and open apps state
        let mut system_tray = RefCell::new(SystemTrayItems {
            minimize_item: tauri::menu::MenuItem {
                icon: Some(vec![0u8; 32]),
                label: "Minimize".to_string(),
                target: None,
                accelerator: None,
                id: String::new(),
            },
            restore_item: tauri::menu::MenuItem {
                icon: Some(vec![0u8; 32]),
                label: "Restore".to_string(),
                target: None,
                accelerator: None,
                id: String::new(),
            },
            hide_item: tauri::menu::MenuItem {
                icon: Some(vec![0u8; 32]),
                label: "Hide Taskbar".to_string(),
                target: None,
                accelerator: None,
                id: String::new(),
            },
        });

        // Set colored icons for Lucent features
        system_tray.borrow_mut().minimize_item.icon = Some(vec![1; 32]);
        system_tray.borrow_mut().restore_item.icon = Some(vec![0; 32]);
        system_tray.borrow_mut().hide_item.icon = Some(vec![2; 32]);

        // Load git commit tree data from local repository if available
        let commits = load_git_commit_tree_data(&PathBuf::from("."))
            .unwrap_or_else(|_| Vec::new());

        let calendar_month = get_current_month();

        State {
            pinned,
            open_apps: RefCell::new(Vec::new()),
            system_tray,
            git_commit_tree: RefCell::new(commits),
            calendar_month: RefCell::new(calendar_month),
            ai_usage_stats: RefCell::new(AiUsageStats {
                total_tokens: 1_500_000,
                model_distribution: HashMap::from([
                    ("gpt-3.5-turbo".to_string(), 800_000),
                    ("gpt-4o-mini".to_string(), 600_000),
                    ("claude-sonnet".to_string(), 100_000),
                ]),
                average_response_time_ms: 245.5,
                usage_trend: 12.5, // 12.5% increase this month
            }),
            system_controls: RefCell::new(SystemControls {
                volume_level: 75,
                muted: false,
                power_button_visible: true,
                calendar_today: chrono::Local::now().month().try_into().unwrap_or(0),
                calendar_year: chrono::Local::now().year(),
            }),
        }
    }

    /// Load the commit tree widget into the window state
    pub fn load_commit_tree(&self, data: &[(String, String)]) {
        self.git_commit_tree.borrow_mut().clone_from(data);
    }

    /// Get current month as u32 (1-12)
    pub fn get_current_month(&self) -> u32 {
        *self.calendar_month.borrow()
    }

    /// Set calendar month/year from system controls
    pub fn set_calendar_month(&mut self, month: u32, year: u32) {
        *self.calendar_month.borrow_mut() = month;
        self.system_controls.borrow_mut().calendar_today = month;
        self.system_controls.borrow_mut().calendar_year = year;
    }

    /// Get AI usage stats
    pub fn get_ai_usage_stats(&self) -> AiUsageStats {
        *self.ai_usage_stats.borrow()
    }

    /// Get system controls state
    pub fn get_system_controls(&self) -> SystemControls {
        *self.system_controls.borrow()
    }
}

/// Load git commit tree data from repository
fn load_git_commit_tree_data(repo: &PathBuf) -> std::result::Result<Vec<(String, String)>, Box<dyn std::error::Error>> {
    use git2::{Repository, SymbolicRef};

    let mut commits = Vec::new();

    // Check if current directory is a git repo
    if !repo.exists() {
        return Ok(commits);
    }

    // Try to open the repository
    let repo = Repository::open(repo)?;

    // Get symbolic ref (usually 'HEAD')
    let head_ref = repo.find_symbolic_ref("refs/heads/master")
        .or_else(|| repo.find_symbolic_ref("refs/heads/main"))
        .or_else(|| repo.find_symbolic_ref("HEAD"))?;

    // Get commits from the HEAD
    let mut commit_iterator = repo.revwalk();
    commit_iterator.set_range(head_ref)?;
    commit_iterator.set_sort(git2::Sort::SORT_REVERSE);

    let mut seen_hash: HashSet<String> = HashSet::new();

    while let Some(id) = commit_iterator.next()? {
        if !seen_hash.contains(&format!("{:x}", id.to_hex())) {
            let commit = repo.find_commit(id)?;
            let message = commit.message().to_string();

            // Get short hash from commit ID
            let short_hash = format!("{:x}", id)[:6].to_string();

            if commits.len() < 30 {
                seen_hash.insert(short_hash);
                commits.push((short_hash, message));
            }
        }
    }

    // Reverse so newest commits are first
    commits.reverse();

    Ok(commits)
}

/// Execute shell command and return output
fn execute_command(bin: &str, args: &[String]) -> std::result::Result<String, Box<dyn std::error::Error>> {
    use git2;

    let mut cmd = Command::new(bin);
    for arg in args {
        cmd.arg(arg);
    }

    // Parse arguments into command line
    let mut process_builder = ProcessBuilder::new(bin);
    for arg in args {
        process_builder.args.push(arg.clone());
    }

    let output = process_builder.output()?;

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
