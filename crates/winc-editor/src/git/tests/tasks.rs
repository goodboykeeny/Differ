//! 任务的测试：在真实的仓库和工作树里按分支归并任务、列出两种范围的改动。

use super::*;

fn git_at(dir: &Path, args: &[&str]) {
    let done = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(done.status.success(), "git {args:?}");
}

/// 在 `root` 下建一个仓库：`master` 上有一个提交，`.worktrees/` 下另有签出 `branch` 的工作树，
/// 其中提交了一处修改。返回该工作树的目录。
fn project(root: &Path, name: &str, branch: &str) -> PathBuf {
    let main = root.join(name);
    std::fs::create_dir_all(&main).unwrap();
    git_at(&main, &["init", "-q", "-b", "master"]);
    std::fs::write(main.join("a.txt"), "one\n").unwrap();
    git_at(&main, &["add", "."]);
    git_at(&main, &["commit", "-q", "-m", "base"]);
    let tree = root.join(".worktrees").join(format!("{branch}-{name}"));
    let path = tree.to_string_lossy().into_owned();
    git_at(&main, &["worktree", "add", "-q", "-b", branch, &path]);
    std::fs::write(tree.join("a.txt"), "one\ntwo\n").unwrap();
    git_at(&tree, &["commit", "-q", "-am", "change"]);
    tree
}

#[test]
fn baseline_patterns_match_whole_branch_names() {
    let rules = TaskRules::default();
    for name in ["master", "develop", "baseline-4.2.0", "baseline-4.2.1-core"] {
        assert!(rules.is_baseline(name), "{name}");
    }
    for name in ["task-14514", "bugfix/master-crash", "baseline", "mastery"] {
        assert!(!rules.is_baseline(name), "{name}");
    }
}

#[test]
fn worktrees_on_the_same_branch_form_one_task_with_both_ranges() {
    let shell = Shell::with_vars(std::env::vars_os().collect());
    let Ok(git) = Git::find(&shell) else {
        return;
    };
    let root = crate::test_util::scratch("tasks");
    let core = project(&root, "core", "task-1");
    let ui = project(&root, "ui", "task-1");
    project(&root, "scripts", "bugfix-2");
    let (rules, cancel) = (TaskRules::default(), Cancel::default());

    let tasks = git.scan_tasks(std::slice::from_ref(&root), &rules, &cancel);
    let names: Vec<&str> = tasks.iter().map(|t| t.name.as_str()).collect();
    // 主工作树都在 `master` 上，不算任务。
    assert_eq!(names, ["bugfix-2", "task-1"]);
    let projects: Vec<&str> = tasks[1].projects.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(projects, ["core", "ui"]);

    // 未提交的修改和未跟踪的文件。
    std::fs::write(core.join("a.txt"), "one\ntwo\nthree\n").unwrap();
    std::fs::write(core.join("new.txt"), "new\n").unwrap();
    let all = git
        .task_changes(&core, TaskRange::Branch, None, &rules, &cancel)
        .unwrap();
    assert_eq!(all.base_name, "master");
    let seen: Vec<_> = all.files.iter().map(|f| (&f.path, f.change)).collect();
    assert_eq!(
        seen,
        [
            (&core.join("a.txt"), Change::Modified),
            (&core.join("new.txt"), Change::Untracked)
        ]
    );
    assert_eq!(all.files[0].lines, Some((2, 0)));
    let dirty = git
        .task_changes(&core, TaskRange::Uncommitted, None, &rules, &cancel)
        .unwrap();
    assert_eq!(dirty.files.len(), 2);
    assert_eq!(dirty.files[0].lines, Some((1, 0)));

    // 没有未提交的改动：相对基线仍有已提交的那处修改。
    let all = git
        .task_changes(&ui, TaskRange::Branch, None, &rules, &cancel)
        .unwrap();
    assert_eq!(all.files.len(), 1);
    let dirty = git
        .task_changes(&ui, TaskRange::Uncommitted, None, &rules, &cancel)
        .unwrap();
    assert!(dirty.files.is_empty());
}

/// 在 `root` 下建一个仓库：`master` 上一个提交，从它分出的 `4.2.0` 上再一个提交，然后切回
/// `master`。返回仓库的目录。
fn release_repo(root: &Path, name: &str) -> PathBuf {
    let main = root.join(name);
    std::fs::create_dir_all(&main).unwrap();
    git_at(&main, &["init", "-q", "-b", "master"]);
    std::fs::write(main.join("a.txt"), "one\n").unwrap();
    git_at(&main, &["add", "."]);
    git_at(&main, &["commit", "-q", "-m", "base"]);
    git_at(&main, &["checkout", "-q", "-b", "4.2.0"]);
    std::fs::write(main.join("release.txt"), "4.2.0\n").unwrap();
    git_at(&main, &["add", "."]);
    git_at(&main, &["commit", "-q", "-m", "release"]);
    git_at(&main, &["checkout", "-q", "master"]);
    main
}

/// 在工作树 `tree` 里提交一处修改，返回「全部改动」的基线名字和有改动的文件。
fn fixed(git: &Git, tree: &Path) -> (String, Vec<String>) {
    std::fs::write(tree.join("a.txt"), "one\nfix\n").unwrap();
    git_at(tree, &["commit", "-q", "-am", "fix"]);
    let (rules, cancel) = (TaskRules::default(), Cancel::default());
    let changes = git
        .task_changes(tree, TaskRange::Branch, None, &rules, &cancel)
        .unwrap();
    let paths = changes
        .files
        .iter()
        .filter_map(|f| Some(f.path.file_name()?.to_string_lossy().into_owned()))
        .collect();
    (changes.base_name, paths)
}

#[test]
fn branch_changes_compare_with_the_branch_a_task_was_created_from() {
    let shell = Shell::with_vars(std::env::vars_os().collect());
    let Ok(git) = Git::find(&shell) else {
        return;
    };
    let root = crate::test_util::scratch("task-source");
    let on_release = ("4.2.0".to_owned(), vec!["a.txt".to_owned()]);
    let tree = |name: &str| root.join(name).to_string_lossy().into_owned();

    // 建工作树时写明起点。`4.2.0` 不在基线名单里，按名单会跟 `master` 比，多出 `release.txt`。
    let main = release_repo(&root, "explicit");
    let path = tree("explicit-fix");
    git_at(
        &main,
        &["worktree", "add", "-q", "-b", "bugfix/a", &path, "4.2.0"],
    );
    assert_eq!(fixed(&git, Path::new(&path)), on_release);

    // 在 `4.2.0` 上 `git checkout -b`：分支的日志里只记了 `HEAD`。
    let main = release_repo(&root, "switched");
    git_at(&main, &["checkout", "-q", "4.2.0"]);
    git_at(&main, &["checkout", "-q", "-b", "bugfix/b"]);
    assert_eq!(fixed(&git, &main), on_release);

    // 主工作树签出 `4.2.0` 时建工作树，没写起点。
    let main = release_repo(&root, "implicit");
    git_at(&main, &["checkout", "-q", "4.2.0"]);
    let path = tree("implicit-fix");
    git_at(&main, &["worktree", "add", "-q", "-b", "bugfix/c", &path]);
    git_at(&main, &["checkout", "-q", "master"]);
    assert_eq!(fixed(&git, Path::new(&path)), on_release);

    // 在主工作树里 `git checkout -b`，后来才把分支签出到另一个工作树。
    let main = release_repo(&root, "moved");
    git_at(&main, &["checkout", "-q", "4.2.0"]);
    git_at(&main, &["checkout", "-q", "-b", "bugfix/e"]);
    git_at(&main, &["checkout", "-q", "master"]);
    let path = tree("moved-fix");
    git_at(&main, &["worktree", "add", "-q", &path, "bugfix/e"]);
    assert_eq!(fixed(&git, Path::new(&path)), on_release);

    // 克隆时直接签出 `4.2.0`，主工作树从没切换过分支；建工作树时没写起点。
    let origin = release_repo(&root, "cloned-origin");
    let clone = PathBuf::from(tree("cloned"));
    let from = origin.to_string_lossy().into_owned();
    let cloned = [
        "clone",
        "-q",
        "-b",
        "4.2.0",
        &from,
        &clone.to_string_lossy(),
    ];
    git_at(&root, &cloned);
    let path = tree("cloned-fix");
    git_at(&clone, &["worktree", "add", "-q", "-b", "bugfix/f", &path]);
    assert_eq!(fixed(&git, Path::new(&path)), on_release);

    // 主工作树一直签出 `4.2.0`，仓库里还有同名的标签。
    let main = release_repo(&root, "tagged");
    git_at(&main, &["checkout", "-q", "4.2.0"]);
    git_at(&main, &["tag", "4.2.0"]);
    git_at(&main, &["reflog", "expire", "--expire=all", "HEAD"]);
    let path = tree("tagged-fix");
    git_at(&main, &["worktree", "add", "-q", "-b", "bugfix/g", &path]);
    assert_eq!(fixed(&git, Path::new(&path)), on_release);

    // 从远程分支建的分支：起点记成 `origin/4.2.0`，本地没有 `4.2.0`。
    let origin = release_repo(&root, "origin");
    let clone = tree("clone");
    git_at(&root, &["clone", "-q", &origin.to_string_lossy(), &clone]);
    let clone = PathBuf::from(clone);
    git_at(
        &clone,
        &["checkout", "-q", "-b", "bugfix/d", "origin/4.2.0"],
    );
    let remote = ("origin/4.2.0".to_owned(), vec!["a.txt".to_owned()]);
    assert_eq!(fixed(&git, &clone), remote);
}

#[test]
fn branch_changes_fall_back_when_the_source_branch_is_unknown() {
    let shell = Shell::with_vars(std::env::vars_os().collect());
    let Ok(git) = Git::find(&shell) else {
        return;
    };
    let root = crate::test_util::scratch("task-source-unknown");
    let tree = |name: &str| root.join(name).to_string_lossy().into_owned();
    let on = |name: &str, paths: &[&str]| {
        let paths = paths.iter().map(|p| (*p).to_owned()).collect::<Vec<_>>();
        (name.to_owned(), paths)
    };

    // 分支的日志没了：跟最近的基线分支比。
    let main = release_repo(&root, "expired");
    let path = tree("expired-fix");
    git_at(
        &main,
        &["worktree", "add", "-q", "-b", "bugfix/a", &path, "4.2.0"],
    );
    let expire = ["reflog", "expire", "--expire=all", "refs/heads/bugfix/a"];
    git_at(&main, &expire);
    let found = fixed(&git, Path::new(&path));
    assert_eq!(found, on("master", &["a.txt", "release.txt"]));

    // 来源分支已经删掉：同样跟最近的基线分支比。
    let main = release_repo(&root, "deleted");
    let path = tree("deleted-fix");
    git_at(
        &main,
        &["worktree", "add", "-q", "-b", "bugfix/b", &path, "4.2.0"],
    );
    git_at(&main, &["branch", "-q", "-D", "4.2.0"]);
    let found = fixed(&git, Path::new(&path));
    assert_eq!(found, on("master", &["a.txt", "release.txt"]));

    // 克隆下来的任务分支：起点是它自己的远程分支，不算来源；上游与它同名，也不算。
    let origin = release_repo(&root, "origin");
    git_at(&origin, &["branch", "-q", "bugfix/c", "4.2.0"]);
    let clone = PathBuf::from(tree("clone"));
    let from = origin.to_string_lossy().into_owned();
    git_at(&root, &["clone", "-q", &from, &clone.to_string_lossy()]);
    git_at(&clone, &["checkout", "-q", "bugfix/c"]);
    let found = fixed(&git, &clone);
    assert_eq!(found, on("master", &["a.txt", "release.txt"]));

    // 远程名里带 `/`：任务分支自己的远程分支同样不算来源。
    let clone = PathBuf::from(tree("slash"));
    let slash = [
        "clone",
        "-q",
        "-o",
        "forks/origin",
        &from,
        &clone.to_string_lossy(),
    ];
    git_at(&root, &slash);
    git_at(&clone, &["checkout", "-q", "bugfix/c"]);
    let found = fixed(&git, &clone);
    assert_eq!(found, on("master", &["a.txt", "release.txt"]));

    // 来源是另一个名字空间下的同名远程分支：它不是任务分支自己的远程分支，照常算来源。
    git_at(&origin, &["branch", "-q", "team/bugfix/h", "4.2.0"]);
    let clone = PathBuf::from(tree("namespaced"));
    git_at(&root, &["clone", "-q", &from, &clone.to_string_lossy()]);
    let start = ["checkout", "-q", "-b", "bugfix/h", "origin/team/bugfix/h"];
    git_at(&clone, &start);
    let found = fixed(&git, &clone);
    assert_eq!(found, on("origin/team/bugfix/h", &["a.txt"]));

    // 在另一个工作树里建的分支，没写起点：主工作树没签出过那个分支，猜不出来源，按基线名单比。
    let main = release_repo(&root, "elsewhere");
    let other = PathBuf::from(tree("elsewhere-next"));
    let next = [
        "worktree",
        "add",
        "-q",
        "-b",
        "5.0.0",
        &other.to_string_lossy(),
    ];
    git_at(&main, &next);
    std::fs::write(other.join("next.txt"), "5.0.0\n").unwrap();
    git_at(&other, &["add", "."]);
    git_at(&other, &["commit", "-q", "-m", "next"]);
    let path = tree("elsewhere-fix");
    git_at(&other, &["worktree", "add", "-q", "-b", "bugfix/d", &path]);
    let found = fixed(&git, Path::new(&path));
    assert_eq!(found, on("master", &["a.txt", "next.txt"]));
}

#[test]
fn a_task_patch_applies_to_another_worktree_with_untracked_and_renamed_files() {
    let shell = Shell::with_vars(std::env::vars_os().collect());
    let Ok(git) = Git::find(&shell) else {
        return;
    };
    let root = crate::test_util::scratch("task-patch");
    let tree = project(&root, "core", "task-3");
    std::fs::write(tree.join("b.txt"), "b\n").unwrap();
    git_at(&tree, &["add", "."]);
    git_at(&tree, &["commit", "-q", "-m", "add b"]);
    git_at(&tree, &["mv", "b.txt", "c [1].txt"]);
    std::fs::create_dir_all(tree.join("dir")).unwrap();
    std::fs::write(tree.join("dir/new file.txt"), "new\n").unwrap();
    // 不是 UTF-8 的内容（Latin-1 的 é）原样留在补丁里。
    std::fs::write(tree.join("legacy.txt"), b"caf\xe9\n").unwrap();
    std::fs::write(tree.join("a.txt"), "one\ntwo\nthree\n").unwrap();
    let (rules, cancel) = (TaskRules::default(), Cancel::default());

    // 整个项目：已提交、未提交、未跟踪的改动都在，能应用到基线上。
    let changes = (git.task_changes(&tree, TaskRange::Branch, None, &rules, &cancel)).unwrap();
    let base = changes.base.as_deref();
    let patch = (git.task_patch(&tree, base, &changes.files, true, &cancel)).unwrap();
    let main = root.join("core");
    let file = root.join("all.patch");
    std::fs::write(&file, &patch).unwrap();
    git_at(&main, &["apply", &file.to_string_lossy()]);
    let read = |name: &str| std::fs::read_to_string(main.join(name)).unwrap();
    assert_eq!(read("a.txt"), "one\ntwo\nthree\n");
    assert_eq!(read("c [1].txt"), "b\n");
    assert_eq!(read("dir/new file.txt"), "new\n");
    assert_eq!(
        std::fs::read(main.join("legacy.txt")).unwrap(),
        b"caf\xe9\n"
    );

    // 单个文件：只有这个文件的改动；未跟踪的文件是新增。
    let one = |name: &str| {
        let file = (changes.files.iter())
            .find(|f| f.path.ends_with(name))
            .unwrap();
        let patch = git.task_patch(&tree, base, std::slice::from_ref(file), false, &cancel);
        String::from_utf8(patch.unwrap()).unwrap()
    };
    let patch = one("a.txt");
    assert!(patch.starts_with("diff --git a/a.txt b/a.txt"), "{patch}");
    assert_eq!(patch.matches("diff --git").count(), 1, "{patch}");
    let patch = one("new file.txt");
    assert!(patch.contains("new file mode"), "{patch}");
    assert!(patch.contains("+++ b/dir/new file.txt"), "{patch}");
    assert_eq!(one("c [1].txt").matches("diff --git").count(), 1);

    // 只看未提交的改动：补丁里没有已提交的那一处。
    let changes = (git.task_changes(&tree, TaskRange::Uncommitted, None, &rules, &cancel)).unwrap();
    let base = changes.base.as_deref();
    let patch = (git.task_patch(&tree, base, &changes.files, true, &cancel)).unwrap();
    let patch = String::from_utf8_lossy(&patch);
    assert!(
        patch.contains("+three") && !patch.contains("+two"),
        "{patch}"
    );
    assert!(patch.contains("rename from b.txt"), "{patch}");

    let _ = std::fs::remove_dir_all(&root);
}

/// 建一个任务：从 `4.2.0` 分出 `task-9`，我提交一处；别人往 `4.3.0` 提交、改了同一个文件的
/// 另一处，任务分支合并 `4.3.0`；我再提交一处。返回任务的工作树。
fn merged_task(root: &Path) -> PathBuf {
    let main = root.join("core");
    std::fs::create_dir_all(&main).unwrap();
    git_at(&main, &["init", "-q", "-b", "4.2.0"]);
    std::fs::write(main.join("a.txt"), "1\n2\n3\n4\n5\n6\n7\n8\n").unwrap();
    std::fs::write(main.join("other.txt"), "x\n").unwrap();
    git_at(&main, &["add", "a.txt", "other.txt"]);
    git_at(&main, &["commit", "-q", "-m", "base"]);
    let tree = root.join(".worktrees").join("task-9-core");
    let path = tree.to_string_lossy().into_owned();
    git_at(
        &main,
        &["worktree", "add", "-q", "-b", "task-9", &path, "4.2.0"],
    );
    std::fs::write(tree.join("a.txt"), "1\nmine\n3\n4\n5\n6\n7\n8\n").unwrap();
    std::fs::write(tree.join("mine.txt"), "new\n").unwrap();
    git_at(&tree, &["add", "a.txt", "mine.txt"]);
    git_at(&tree, &["commit", "-q", "-m", "mine 1"]);
    git_at(&main, &["checkout", "-q", "-b", "4.3.0"]);
    std::fs::write(main.join("a.txt"), "1\n2\n3\n4\n5\n6\ntheirs\n8\n").unwrap();
    std::fs::write(main.join("other.txt"), "y\n").unwrap();
    let other = ["commit", "-q", "--author=o <o@o>", "-am", "theirs"];
    git_at(&main, &other);
    git_at(&tree, &["merge", "-q", "4.3.0", "-m", "merge"]);
    let merged = "1\nmine\n3\nmine too\n5\n6\ntheirs\n8\n";
    std::fs::write(tree.join("a.txt"), merged).unwrap();
    git_at(&tree, &["commit", "-q", "-am", "mine 2"]);
    tree
}

fn names(changes: &TaskChanges) -> Vec<String> {
    let name = |f: &CommitFile| f.path.file_name().unwrap().to_string_lossy().into_owned();
    changes.files.iter().map(name).collect()
}

#[test]
fn my_commits_leave_out_merged_changes_and_survive_merging_into_a_release() {
    let Some(git) = real_git() else {
        return;
    };
    let root = crate::test_util::scratch("task-mine");
    let tree = merged_task(&root);
    let (rules, cancel) = (TaskRules::default(), Cancel::default());

    // 全部改动相对 `4.2.0`：别人提交到 `4.3.0` 的文件也在里面。
    let all = (git.task_changes(&tree, TaskRange::Branch, None, &rules, &cancel)).unwrap();
    assert_eq!(all.base_name, "4.2.0");
    assert_eq!(names(&all), ["a.txt", "mine.txt", "other.txt"]);
    assert!(all.bases.contains(&"4.3.0".to_owned()), "{:?}", all.bases);
    assert!(!all.bases.contains(&"task-9".to_owned()));

    // 换成相对 `4.3.0`：只剩任务自己的改动；不存在的分支不算数。
    let chosen = Some("4.3.0");
    let newer = (git.task_changes(&tree, TaskRange::Branch, chosen, &rules, &cancel)).unwrap();
    assert_eq!(newer.base_name, "4.3.0");
    assert_eq!(names(&newer), ["a.txt", "mine.txt"]);
    let gone = Some("4.9.9");
    let gone = (git.task_changes(&tree, TaskRange::Branch, gone, &rules, &cancel)).unwrap();
    assert_eq!(gone.base_name, "4.2.0");

    // 只看我的提交：两个提交，别人的那一行不算。
    let mine_only = |git: &Git| {
        let mine = (git.task_changes(&tree, TaskRange::Mine, None, &rules, &cancel)).unwrap();
        assert!(mine.synthetic);
        assert_eq!(names(&mine), ["a.txt", "mine.txt"]);
        let a = mine
            .files
            .iter()
            .find(|f| f.path.ends_with("a.txt"))
            .unwrap();
        assert_eq!(a.lines, Some((2, 2)));
        let base = mine.base.as_deref().unwrap();
        let old = git.content_at(&tree, base, &a.path, &cancel).unwrap();
        assert_eq!(old.unwrap(), b"1\n2\n3\n4\n5\n6\ntheirs\n8\n");
        let patch =
            (git.task_patch(&tree, mine.base.as_deref(), &mine.files, true, &cancel)).unwrap();
        let patch = String::from_utf8_lossy(&patch).into_owned();
        assert!(
            patch.contains("+mine too") && !patch.contains("+theirs"),
            "{patch}"
        );
        assert!(!patch.contains("other.txt"), "{patch}");
    };
    mine_only(&git);

    // 任务合进 `4.3.0`，别人接着改了我改过的一行，任务分支再跟上去：我的改动还在，那一行算别人的。
    let main = root.join("core");
    git_at(&main, &["merge", "-q", "task-9", "-m", "merge task"]);
    let later = "1\nmine\n3\ntheirs now\n5\n6\ntheirs\n8\n";
    std::fs::write(main.join("a.txt"), later).unwrap();
    let other = ["commit", "-q", "--author=o <o@o>", "-am", "theirs 2"];
    git_at(&main, &other);
    git_at(&tree, &["merge", "-q", "4.3.0", "-m", "merge again"]);
    let mine = (git.task_changes(&tree, TaskRange::Mine, None, &rules, &cancel)).unwrap();
    assert_eq!(names(&mine), ["a.txt", "mine.txt"]);
    let a = mine
        .files
        .iter()
        .find(|f| f.path.ends_with("a.txt"))
        .unwrap();
    assert_eq!(a.lines, Some((1, 1)));

    // 未提交的改动也算我的。
    std::fs::write(tree.join("draft.txt"), "draft\n").unwrap();
    let mine = (git.task_changes(&tree, TaskRange::Mine, None, &rules, &cancel)).unwrap();
    assert_eq!(names(&mine), ["a.txt", "draft.txt", "mine.txt"]);
}

#[test]
fn my_commits_count_pushed_commits_in_a_clone_and_need_a_trusted_config() {
    let Some(git) = real_git() else {
        return;
    };
    let root = crate::test_util::scratch("task-mine-clone");
    merged_task(&root);
    let rules = TaskRules {
        baselines: vec!["4.*".to_owned()],
    };
    let cancel = Cancel::default();

    // 克隆后签出远程的任务分支：分支的起点是远程的同名分支，不算分叉点，改按基线分支找；
    // 已经推上去的提交仍算我的。
    let clone = root.join("clone");
    let from = root.join("core").to_string_lossy().into_owned();
    git_at(&root, &["clone", "-q", &from, "clone"]);
    git_at(&clone, &["checkout", "-q", "task-9"]);
    let clone = winc_config::files::canonicalize(&clone).unwrap();
    let mine = (git.task_changes(&clone, TaskRange::Mine, None, &rules, &cancel)).unwrap();
    assert_eq!(names(&mine), ["a.txt", "mine.txt"]);

    // 仓库的配置里有合并驱动：信任之前不做撤销提交用的合并，其他范围照常。
    git_at(&clone, &["config", "merge.x.driver", "false"]);
    git.inspect(&clone).unwrap();
    assert!(
        git.task_changes(&clone, TaskRange::Mine, None, &rules, &cancel)
            .is_err()
    );
    assert!(
        git.task_changes(&clone, TaskRange::Branch, None, &rules, &cancel)
            .is_ok()
    );

    // 没有我的提交要撤销时不做合并，未提交的改动照常列出。
    git_at(&clone, &["checkout", "-q", "-b", "task-10", "4.3.0"]);
    std::fs::write(clone.join("draft.txt"), "draft\n").unwrap();
    let mine = (git.task_changes(&clone, TaskRange::Mine, None, &rules, &cancel)).unwrap();
    assert_eq!(names(&mine), ["draft.txt"]);

    // 从带前缀的本地分支建的同名分支：起点仍是分叉点，那个分支后来追上任务也不影响。
    git_at(&clone, &["config", "--unset", "merge.x.driver"]);
    git.inspect(&clone).unwrap();
    git_at(
        &clone,
        &["checkout", "-q", "-b", "feature/task-11", "4.3.0"],
    );
    git_at(
        &clone,
        &["checkout", "-q", "-b", "task-11", "feature/task-11"],
    );
    git_at(&clone, &["add", "draft.txt"]);
    git_at(&clone, &["commit", "-q", "-m", "draft"]);
    git_at(&clone, &["branch", "-f", "feature/task-11", "task-11"]);
    let mine = (git.task_changes(&clone, TaskRange::Mine, None, &rules, &cancel)).unwrap();
    assert_eq!(names(&mine), ["draft.txt"]);
    assert!(
        mine.synthetic && mine.base_name.contains('1'),
        "{}",
        mine.base_name
    );
}

#[test]
fn old_gits_revert_a_commit_in_a_scratch_index() {
    let Some(git) = real_git() else {
        return;
    };
    let root = crate::test_util::scratch("task-mine-index");
    let tree = merged_task(&root);
    let cancel = Cancel::default();
    let before = std::fs::read(tree.join("a.txt")).unwrap();
    let reverted = git
        .revert_in_index(&tree, "HEAD^{tree}", "HEAD", &cancel)
        .unwrap();
    let path = tree.join("a.txt");
    let old = git.content_at(&tree, &reverted, &path, &cancel).unwrap();
    assert_eq!(old.unwrap(), b"1\nmine\n3\n4\n5\n6\ntheirs\n8\n");
    // 工作区和暂存区没有动。
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let mut status = Command::new("git");
    status.arg("-C").arg(&tree).args(["status", "--porcelain"]);
    let status = status.output().unwrap();
    assert!(status.stdout.is_empty());
}
