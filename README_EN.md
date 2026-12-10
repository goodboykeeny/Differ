<div align="center">
  <img src="crates/winc-app/assets/icon.svg" width="120" alt="Differ" />
  <h1>Differ</h1>
  <p><b>One task, several repositories, one place to review the changes</b></p>
  <p><a href="README.md">中文</a> · English</p>
  <a href="https://github.com/goodboykeeny/Differ/releases"><img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey?style=flat-square" alt="Platform"></a>
  <a href="rust-toolchain.toml"><img src="https://img.shields.io/badge/built%20with-Rust-orange?style=flat-square&logo=rust" alt="Rust"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg?style=flat-square" alt="License"></a>
</div>

## About

A single task often touches a backend, a frontend, and a deployment repository. The changes end up spread across several repositories, and reviewing them means switching between windows.

Differ is a desktop app that groups local Git worktrees into one task by branch name. When several projects have `task-1042` checked out, their changed files are listed in one place, and selecting a file opens its side-by-side diff.

## Preview

<p align="center">
  <img src=".github/assets/screenshot-tasks.png" alt="The Tasks view in Differ: changed files grouped by project on the left, a side-by-side diff on the right" width="900">
</p>

<p align="center"><sub>Task <code>task-1042</code> changes 5 files in three projects (api, deploy, web), all listed in one sidebar.</sub></p>

<p align="center">
  <img src=".github/assets/screenshot-blame.png" alt="Line-by-line blame on both sides of a task diff: an author and date column, with the commit shown on hover" width="900">
</p>

<p align="center"><sub>Right-click in a diff to turn on blame: each side gets an author and date column, hover shows the commit, and a click opens it in the log.</sub></p>

## Features

- **Grouped by task**: scans the open folder, its immediate subfolders and their `.worktrees/` directories, plus the linked worktrees of every repository it finds. Projects with the same branch checked out form one task
- **Three ranges**: **All changes** shows everything since the task branch was cut from its source branch, **My commits** counts only your own commits on the task branch, **Uncommitted** shows only what is not committed yet
- **Pick the base yourself**: select the base name in a project row to compare with another branch
- **Review across projects**: next and previous file stay in the same diff tab, even when the next file belongs to another project
- **Blame in the diff**: shows line-by-line blame on the working-tree side of a task diff, and selecting a row opens that commit in the project's log
- **Two themes**: Graphite Night is a neutral dark grey with a blue accent, Graphite Day is a warm paper white with a navy accent and a serif interface font

## Install

Installers for each system are published on the [Releases](https://github.com/goodboykeeny/Differ/releases) page.

To run from source, install Git and [Rust](https://rustup.rs/) (plus the Xcode Command Line Tools on macOS). The toolchain version is pinned in [`rust-toolchain.toml`](rust-toolchain.toml):

```sh
git clone --branch dev https://github.com/goodboykeeny/Differ.git
cd Differ
cargo run --locked --release -- "$HOME/Projects"
```

Replace `"$HOME/Projects"` with the folder that holds your repositories. The built executable is `target/release/differ`.

## Usage

1. Open the folder that holds your projects, then select **Tasks** in the sidebar
2. Select a task branch such as `task-1042`. Its changed files are listed by project, and the keyword buttons filter the task list
3. Select a file to see its side-by-side diff, then step through the whole task with next and previous

| Range | Compares | Includes |
| :--- | :--- | :--- |
| **All changes** | The working tree with the merge base of the source branch | Committed and uncommitted changes |
| **My commits** | The working tree with `HEAD` minus your commits | Your commits on the task branch and uncommitted changes; merged-in changes and other authors' commits are left out |
| **Uncommitted** | The working tree with `HEAD` | Staged, unstaged, and untracked files |

The source branch is the one the task branch was created from: a `bugfix/…` branch cut from `4.2.0` is compared with `4.2.0`, without adding it to the baselines. Differ reads the start point from Git's reflog, so branches made with `git checkout -b`, `git switch -c`, `git branch` and `git worktree add -b` are all recognized.

When a newer release branch was merged into the task branch later (cut from `4.2.0`, then merged `4.3.0` before committing), **All changes** also lists other people's commits. Select **My commits** instead, or select the base name in the project row and compare with `4.3.0`. The chosen base is remembered, and **Detected automatically** in the menu restores the default.

When the start point cannot be read (the branch was cloned, the reflog expired, or the source branch was deleted), Differ uses the upstream branch if it has a different name from the task branch, then the nearest baseline branch, then falls back to `HEAD`.

## Configuration

By default Differ scans the open folder. To fix the scan folders, the filter keywords, or the baseline branches, add a `tasks` section to the config file:

```json
{
  "tasks": {
    "roots": ["~/Projects"],
    "keywords": ["bugfix", "task"],
    "baselines": ["master", "main", "develop", "dev", "release-*"]
  }
}
```

| Field | What it sets | When omitted |
| :--- | :--- | :--- |
| `roots` | The folders to scan | The open folder is scanned |
| `keywords` | The filter buttons above the task list | `bugfix` and `task` |
| `baselines` | The baseline branches, which are left out of the task list; a task whose source branch cannot be read is compared with the nearest one. `*` matches any sequence of characters | A built-in set of common trunk branch names |

Where the config file lives:

| System | Path |
| :--- | :--- |
| macOS | `~/Library/Application Support/differ/config.json` |
| Windows | `%APPDATA%\differ\config.json` |
| Linux | `~/.config/differ/config.json` |

## Credits

Differ is built on the [Winc](https://github.com/DEEIX-AI/Winc) editor. Editing, the terminal, the Git log and the rest come from Winc, and Differ adds the Tasks view on top.

## License

[GPL-3.0-or-later](LICENSE). See [NOTICE](NOTICE) for copyright and third-party attribution.
