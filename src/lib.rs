use zed_extension_api::{self as zed, Result, SlashCommand, SlashCommandOutput, SlashCommandOutputSection};

struct RubyRunTests;

/// Detect whether the project uses spec/ or test/ directory.
/// Returns "spec", "test", or None.
fn detect_test_folder(worktree: &zed::Worktree) -> Option<&'static str> {
    // Worktree::read_text_file will error for directories; instead we check
    // for a known sentinel file. If neither exists we fall back to None.
    if worktree.read_text_file("spec/.keep").is_ok()
        || worktree.read_text_file("spec/spec_helper.rb").is_ok()
        || worktree.read_text_file("spec/rails_helper.rb").is_ok()
    {
        return Some("spec");
    }
    if worktree.read_text_file("test/.keep").is_ok()
        || worktree.read_text_file("test/test_helper.rb").is_ok()
        || worktree.read_text_file("test/application_system_test_case.rb").is_ok()
    {
        return Some("test");
    }
    None
}

/// Given a relative file path (relative to worktree root) compute the
/// corresponding test file path.
fn to_test_path(rel_path: &str, test_folder: &str) -> String {
    // Strip leading "app/" if present (Rails convention)
    let stripped = rel_path.strip_prefix("app/").unwrap_or(rel_path);
    // Replace .rb suffix with _spec.rb / _test.rb
    let stem = stripped.strip_suffix(".rb").unwrap_or(stripped);
    format!("{}/{stem}_{test_folder}.rb", test_folder)
}

/// Given a relative test file path compute the corresponding source file path.
fn to_source_path(rel_path: &str, test_folder: &str) -> String {
    // Remove leading "spec/" or "test/"
    let without_prefix = rel_path
        .strip_prefix(&format!("{test_folder}/"))
        .unwrap_or(rel_path);

    // Remove _spec.rb / _test.rb suffix
    let suffix = format!("_{test_folder}.rb");
    let stem = without_prefix
        .strip_suffix(&suffix)
        .unwrap_or(without_prefix);

    // Decide whether to add "app/" prefix: skip for lib/ paths.
    if stem.starts_with("lib/") {
        format!("{stem}.rb")
    } else {
        format!("app/{stem}.rb")
    }
}

fn is_test_file(path: &str, test_folder: &str) -> bool {
    let suffix = format!("_{test_folder}.rb");
    path.ends_with(&suffix)
}

impl zed::Extension for RubyRunTests {
    fn new() -> Self {
        Self
    }

    fn complete_slash_command_argument(
        &self,
        command: SlashCommand,
        _args: Vec<String>,
    ) -> Result<Vec<zed::SlashCommandArgumentCompletion>, String> {
        match command.name.as_str() {
            "ruby-toggle" | "ruby-run" | "ruby-run-line" => Ok(vec![]),
            cmd => Err(format!("unknown command: {cmd}")),
        }
    }

    /// Slash commands:
    ///   /ruby-toggle <relative-file-path>
    ///   /ruby-run <relative-file-path>
    ///   /ruby-run-line <relative-file-path> <line-number>
    fn run_slash_command(
        &self,
        command: SlashCommand,
        args: Vec<String>,
        worktree: Option<&zed::Worktree>,
    ) -> Result<SlashCommandOutput, String> {
        let worktree = worktree.ok_or("no worktree available — open a project first")?;

        let test_folder = detect_test_folder(worktree)
            .ok_or("could not find spec/ or test/ directory in project root")?;

        match command.name.as_str() {
            // ── /ruby-toggle <relative-file-path> ──────────────────────────
            "ruby-toggle" => {
                let rel_path = args.first().ok_or("usage: /ruby-toggle <relative-file-path>")?;
                let target = if is_test_file(rel_path, test_folder) {
                    to_source_path(rel_path, test_folder)
                } else {
                    to_test_path(rel_path, test_folder)
                };

                Ok(SlashCommandOutput {
                    sections: vec![SlashCommandOutputSection {
                        range: (0..target.len()).into(),
                        label: "Toggle target".into(),
                    }],
                    text: target,
                })
            }

            // ── /ruby-run <relative-file-path> ─────────────────────────────
            "ruby-run" => {
                let rel_path = args.first().ok_or("usage: /ruby-run <relative-file-path>")?;
                let test_path = if is_test_file(rel_path, test_folder) {
                    rel_path.clone()
                } else {
                    to_test_path(rel_path, test_folder)
                };

                let command = if test_folder == "spec" {
                    format!("bundle exec rspec {test_path}")
                } else {
                    format!("bundle exec rails t {test_path}")
                };

                Ok(SlashCommandOutput {
                    sections: vec![SlashCommandOutputSection {
                        range: (0..command.len()).into(),
                        label: "Run command".into(),
                    }],
                    text: command,
                })
            }

            // ── /ruby-run-line <relative-file-path> <line> ─────────────────
            "ruby-run-line" => {
                if args.len() < 2 {
                    return Err("usage: /ruby-run-line <relative-file-path> <line-number>".into());
                }
                let rel_path = &args[0];
                let line = &args[1];

                if !is_test_file(rel_path, test_folder) {
                    return Err("current file is not a test file".into());
                }

                let command = if test_folder == "spec" {
                    format!("bundle exec rspec {rel_path}:{line}")
                } else {
                    format!("bundle exec rails t {rel_path}:{line}")
                };

                Ok(SlashCommandOutput {
                    sections: vec![SlashCommandOutputSection {
                        range: (0..command.len()).into(),
                        label: "Run command (line)".into(),
                    }],
                    text: command,
                })
            }

            cmd => Err(format!("unknown command: {cmd}")),
        }
    }
}

zed::register_extension!(RubyRunTests);
