# Ruby Run Tests — Zed Extension

Toggle between Ruby source/test files and run RSpec or Minitest, mirroring the VSCode [ruby-run-tests](https://github.com/mtayllan/vscode-ruby-run-tests) extension.

## Features

| Action | Default keybinding | VSCode equivalent |
|--------|--------------------|-------------------|
| Toggle between source ↔ test file | `alt-d` | `alt-d` |
| Run tests for current file | `alt-f` | `alt-f` |
| Run test at current line | `alt-v` | `alt-v` |

Auto-detects `spec/` (RSpec) or `test/` (Minitest/Rails) and runs the appropriate test runner.

## Installation

### 1. Install the script

The shell script does all the heavy lifting. Copy it to somewhere on your `$PATH`:

```sh
cp scripts/ruby_run_tests.sh /usr/local/bin/ruby_run_tests.sh
chmod +x /usr/local/bin/ruby_run_tests.sh
```

### 2. Add tasks to Zed

Merge the contents of `config/tasks.json` into `~/.config/zed/tasks.json`:

```json
[
  {
    "label": "Ruby: Run Test File",
    "command": "ruby_run_tests.sh",
    "args": ["run", "$ZED_FILE", "$ZED_WORKTREE_ROOT"],
    "use_new_terminal": false,
    "allow_concurrent_runs": false,
    "reveal": "always",
    "tags": ["ruby", "test"]
  },
  {
    "label": "Ruby: Run Test at Line",
    "command": "ruby_run_tests.sh",
    "args": ["run-line", "$ZED_FILE", "$ZED_WORKTREE_ROOT", "$ZED_ROW"],
    "use_new_terminal": false,
    "allow_concurrent_runs": false,
    "reveal": "always",
    "tags": ["ruby", "test"]
  },
  {
    "label": "Ruby: Toggle Test / Source",
    "command": "ruby_run_tests.sh",
    "args": ["toggle", "$ZED_FILE", "$ZED_WORKTREE_ROOT"],
    "use_new_terminal": false,
    "allow_concurrent_runs": false,
    "reveal": "never",
    "tags": ["ruby", "test"]
  }
]
```

### 3. Add keybindings to Zed

Merge the contents of `config/keymap.json` into `~/.config/zed/keymap.json`:

```json
[
  {
    "context": "Editor && extension == ruby",
    "bindings": {
      "alt-d": { "task::Spawn": { "task_name": "Ruby: Toggle Test / Source" } },
      "alt-f": { "task::Spawn": { "task_name": "Ruby: Run Test File" } },
      "alt-v": { "task::Spawn": { "task_name": "Ruby: Run Test at Line" } }
    }
  }
]
```

### 4. Install the Zed extension (for slash commands)

In Zed: **Extensions → Install Dev Extension** → select this directory.

The WASM extension adds slash commands to the AI assistant panel:

```
/ruby-toggle spec/models/user_spec.rb
/ruby-run app/models/user.rb
/ruby-run-line spec/models/user_spec.rb 42
```

## File naming conventions

Follows the same Rails conventions as the VSCode extension:

| Source file | Test file |
|------------|-----------|
| `app/models/user.rb` | `spec/models/user_spec.rb` |
| `app/controllers/users_controller.rb` | `spec/controllers/users_controller_spec.rb` |
| `app/models/user.rb` | `test/models/user_test.rb` |
| `lib/utils.rb` | `spec/lib/utils_spec.rb` |

## Building from source

Requires Rust installed via `rustup` (not Homebrew).

```sh
cargo build --release --target wasm32-wasip1
```

Zed handles this automatically when you install a dev extension.

## Publishing to the Zed Extension Registry

1. Create a public GitHub repository for this extension
2. Submit a PR to [zed-industries/extensions](https://github.com/zed-industries/extensions):
   - Add a Git submodule under `extensions/ruby-run-tests`
   - Add an entry to `extensions.toml`

## Differences from the VSCode version

| Feature | VSCode | Zed |
|---------|--------|-----|
| Toggle file | Opens in editor instantly | Opens via `zed` CLI (requires Zed CLI in PATH) |
| Run test file | Terminal command via keybinding | Zed Task via keybinding |
| Run test at line | Terminal command via keybinding | Zed Task via keybinding |
| Auto-detection | In-process (TypeScript) | Shell script |
| Slash commands | N/A | Available in AI panel |
