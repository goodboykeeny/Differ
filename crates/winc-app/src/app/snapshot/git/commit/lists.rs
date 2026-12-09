//! 自定义更改列表的测试：新建、移动、重命名、删除，以及记在状态里的内容。

use super::*;
use crate::app::input::context_menu::{MenuCommand, MenuTarget};

/// 改动列表里各组的标题，自上而下。
fn group_titles(app: &App) -> Vec<String> {
    let rows = app.commit_rows();
    let groups = rows.iter().filter_map(|row| match row {
        CommitRow::Group(group) => Some(app.git.commit.group_title(*group).to_owned()),
        _ => None,
    });
    groups.collect()
}

#[test]
fn changed_files_move_into_a_named_change_list_and_back() {
    let Some((mut app, root)) = git_app("git-change-lists", false) else {
        return;
    };
    // `make_repo` 修改过 `src/main.rs`；再暂存一个新文件，两个都在「更改」一组。
    let (main, extra) = (root.join("src/main.rs"), root.join("extra.txt"));
    std::fs::write(&extra, "x\n").unwrap();
    git_in(&root, &["add", "-A"]);
    app.git_refresh();
    app.run_action(Action::ShowCommit);
    paint(&mut app);
    let changes = app.git.commit.group_title(CommitGroup::Changes).to_owned();
    assert_eq!(group_titles(&app), std::slice::from_ref(&changes));

    // 文件的菜单里新建更改列表：输入名称后文件移进去，列表排在「更改」之后。
    app.open_context_menu(MenuTarget::CommitFile(main.clone()), (0.0, 0.0));
    app.run_menu_command(MenuCommand::CommitNewList);
    assert_eq!(app.focus, Focus::Prompt);
    app.bars.goto_input.as_mut().unwrap().set_text(" local ");
    app.submit_prompt();
    assert_eq!(group_titles(&app), [changes.clone(), "local".to_owned()]);
    let status = app.git.status.clone().unwrap();
    let entry = |path: &Path| status.entries.iter().find(|e| e.path == path).unwrap();
    assert!(app.git.commit.holds(CommitGroup::List(0), entry(&main)));
    assert!(!app.git.commit.holds(CommitGroup::Changes, entry(&main)));
    assert!(app.git.commit.holds(CommitGroup::Changes, entry(&extra)));
    // 记在状态里，按仓库分开。
    assert_eq!(
        app.state.change_lists,
        [(
            root.clone(),
            vec![winc_config::ChangeList {
                name: "local".into(),
                files: vec![main.clone()],
                ..Default::default()
            }],
        )]
    );
    // 暂存区视图里没有自定义的列表。
    app.run_commit_more_command(MenuCommand::CommitStagingArea);
    assert!(!group_titles(&app).contains(&"local".to_owned()));
    app.run_commit_more_command(MenuCommand::CommitChangeList);

    // 另一个文件移进已有的列表。
    app.open_context_menu(MenuTarget::CommitFile(extra.clone()), (0.0, 0.0));
    app.run_menu_command(MenuCommand::CommitMoveToList(Some(0)));
    assert_eq!(
        app.git.commit.lists()[0].files,
        [main.clone(), extra.clone()]
    );

    // 重命名：标题行的菜单。
    app.open_context_menu(
        MenuTarget::CommitList(root.clone(), Some("local".into())),
        (0.0, 0.0),
    );
    app.run_menu_command(MenuCommand::CommitRenameList);
    app.bars.goto_input.as_mut().unwrap().set_text("later");
    app.submit_prompt();
    assert_eq!(group_titles(&app), [changes.clone(), "later".to_owned()]);

    // 移回默认的「更改」；空了的列表还显示着，可以删除。
    app.open_context_menu(MenuTarget::CommitFile(main.clone()), (0.0, 0.0));
    app.run_menu_command(MenuCommand::CommitMoveToList(None));
    app.open_context_menu(MenuTarget::CommitFile(extra.clone()), (0.0, 0.0));
    app.run_menu_command(MenuCommand::CommitMoveToList(None));
    assert_eq!(group_titles(&app), [changes.clone(), "later".to_owned()]);
    paint(&mut app);
    app.open_context_menu(
        MenuTarget::CommitList(root.clone(), Some("later".into())),
        (0.0, 0.0),
    );
    app.run_menu_command(MenuCommand::CommitDeleteList);
    assert_eq!(group_titles(&app), [changes]);
    assert!(app.state.change_lists.is_empty());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn deleting_a_change_list_returns_its_files_to_changes() {
    let Some((mut app, root)) = git_app("git-change-lists-delete", false) else {
        return;
    };
    let main = root.join("src/main.rs");
    app.run_action(Action::ShowCommit);
    app.new_change_list(root.clone(), "first", Vec::new());
    app.new_change_list(root.clone(), "second", vec![main.clone()]);
    paint(&mut app);
    // 右键点在自定义列表的标题行上：菜单是重命名、删除。
    let (band, _) = *(app.hits.commit.iter())
        .find(|(_, t)| *t == CommitTarget::Group(CommitGroup::List(1)))
        .unwrap();
    right_click(&mut app, (band.x + 60.0, band.y + band.h / 2.0));
    let commands: Vec<MenuCommand> = menu_commands(&app).into_iter().map(|(c, _)| c).collect();
    assert!(commands.contains(&MenuCommand::CommitNewList));
    assert!(commands.contains(&MenuCommand::CommitActivateList));
    assert!(commands.contains(&MenuCommand::CommitRenameList));
    assert!(commands.contains(&MenuCommand::CommitDeleteList));
    app.run_menu_command(MenuCommand::CommitDeleteList);
    let status = app.git.status.clone().unwrap();
    let entry = status.entries.iter().find(|e| e.path == main).unwrap();
    assert!(app.git.commit.holds(CommitGroup::Changes, entry));
    assert_eq!(app.git.commit.lists().len(), 1);
    assert_eq!(app.git.commit.lists()[0].name, "first");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_change_list_prompt_edits_the_repository_it_was_opened_for() {
    let Some((mut app, root)) = git_app("git-change-lists-prompt", false) else {
        return;
    };
    let main = root.join("src/main.rs");
    app.run_action(Action::ShowCommit);
    paint(&mut app);
    app.open_context_menu(MenuTarget::CommitFile(main.clone()), (0.0, 0.0));
    app.run_menu_command(MenuCommand::CommitNewList);
    // 输入框开着的时候换了仓库：列表仍然建在原来的仓库里。
    let other = root.join("elsewhere");
    app.git.root = Some(other.clone());
    app.bars.goto_input.as_mut().unwrap().set_text("local");
    app.submit_prompt();
    assert_eq!(app.state.change_lists.len(), 1);
    assert_eq!(app.state.change_lists[0].0, root);
    assert_eq!(app.state.change_lists[0].1[0].files, [main]);
    assert!(app.git.commit.lists().is_empty());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn empty_change_lists_stay_listed_in_a_clean_repository() {
    let Some((mut app, root)) = git_app("git-change-lists-clean", false) else {
        return;
    };
    app.run_action(Action::ShowCommit);
    app.new_change_list(root.clone(), "local", Vec::new());
    // 提交掉全部更改：仓库干净了，列表的标题行还在，可以改名、删除。
    git_in(&root, &["add", "-A"]);
    git_in(&root, &["commit", "-q", "-m", "all"]);
    // 领先上游一个提交：空状态里有「推送」。
    let remote = [
        "remote",
        "add",
        "origin",
        "https://example.invalid/repo.git",
    ];
    git_in(&root, &remote);
    git_in(&root, &["update-ref", "refs/remotes/origin/main", "HEAD~1"]);
    git_in(&root, &["branch", "-q", "--set-upstream-to=origin/main"]);
    app.git_refresh();
    assert!(app.git.status.as_ref().unwrap().entries.is_empty());
    paint(&mut app);
    let (band, _) = *(app.hits.commit.iter())
        .find(|(_, t)| *t == CommitTarget::Group(CommitGroup::List(0)))
        .expect("the empty list has a header row");
    // 列表下面照常是空状态里下一步的按钮。
    let (next, _) = *(app.hits.commit.iter())
        .find(|(_, t)| *t == CommitTarget::NextStep)
        .expect("the next step stays under the empty lists");
    assert!(next.y >= band.bottom());
    right_click(&mut app, (band.x + 60.0, band.y + band.h / 2.0));
    app.run_menu_command(MenuCommand::CommitDeleteList);
    paint(&mut app);
    assert!(
        app.hits
            .commit
            .iter()
            .all(|(_, t)| !matches!(t, CommitTarget::Group(_)))
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// 真实标题命中、菜单、文本输入到状态刷新：旧改动不因切换活动列表而移动。
#[test]
fn header_menus_create_empty_siblings_and_route_only_new_changes() {
    let Some((mut app, root)) = git_app("git-list-header-active", false) else {
        return;
    };
    let main = root.join("src/main.rs");
    app.run_action(Action::ShowCommit);
    let right_header = |app: &mut App, target: CommitTarget| {
        paint(app);
        let (band, _) = app.hits.commit.iter().find(|(_, t)| *t == target).unwrap();
        let point = (band.x + 60.0, band.y + band.h / 2.0);
        right_click(app, point);
    };
    let submit_name = |app: &mut App, name: &str| {
        app.run_menu_command(MenuCommand::CommitNewList);
        assert_eq!(app.focus, Focus::Prompt);
        app.bars.goto_input.as_mut().unwrap().set_text(name);
        app.submit_prompt();
    };
    right_header(&mut app, CommitTarget::Group(CommitGroup::Changes));
    assert!(menu_commands(&app).contains(&(MenuCommand::CommitDeleteList, false)));
    submit_name(&mut app, "config");
    right_header(&mut app, CommitTarget::Group(CommitGroup::List(0)));
    submit_name(&mut app, "docs");
    assert!(app.git.commit.lists().iter().all(|l| l.files.is_empty()));

    right_header(&mut app, CommitTarget::Group(CommitGroup::List(0)));
    app.run_menu_command(MenuCommand::CommitActivateList);
    assert!(app.is_active_change_list(Some("config")));
    assert!(app.git.commit.lists()[0].files.is_empty());
    let added = root.join("later.txt");
    std::fs::write(&added, "later\n").unwrap();
    git_in(&root, &["add", "--", "later.txt"]);
    app.git_refresh();
    assert_eq!(
        app.git.commit.lists()[0].files.as_slice(),
        std::slice::from_ref(&added)
    );
    app.move_to_change_list(std::slice::from_ref(&added), None);
    app.git_refresh();
    assert!(app.git.commit.lists()[0].files.is_empty());
    assert!(
        app.change_list_members(CommitGroup::Changes)
            .contains(&main)
    );
    assert!(
        app.change_list_members(CommitGroup::Changes)
            .contains(&added)
    );
    // 管理元数据不改实际文件或暂存区。
    assert_eq!(std::fs::read_to_string(&added).unwrap(), "later\n");
    let _ = std::fs::remove_dir_all(root);
}

/// 从非活动仓库里的空列表新建同级列表，绝不能建到先前的活动仓库。
#[test]
fn secondary_repository_list_headers_are_visible_and_operate_on_the_owner() {
    let Some((mut app, a, b)) = super::others::two_repositories("git-secondary-list-menu", false)
    else {
        return;
    };
    app.run_action(Action::ShowCommit);
    app.new_change_list(b.clone(), "config", vec![b.join("src/main.rs")]);
    app.new_change_list(b.clone(), "empty", Vec::new());
    assert_eq!(app.git.root.as_deref(), Some(a.as_path()));
    paint(&mut app);
    let target = CommitTarget::OtherGroup(1, crate::app::OtherGroup::List(1));
    let band = app
        .hits
        .commit
        .iter()
        .find(|(_, t)| *t == target)
        .expect("inactive empty header")
        .0;
    right_click(&mut app, (band.x + 60.0, band.y + band.h / 2.0));
    assert_eq!(app.git.root.as_deref(), Some(b.as_path()));
    assert!(menu_commands(&app).contains(&(MenuCommand::CommitNewList, true)));
    app.run_menu_command(MenuCommand::CommitNewList);
    app.bars.goto_input.as_mut().unwrap().set_text("sibling");
    app.submit_prompt();
    assert!(app.change_lists_for_repo(&a).is_empty());
    assert_eq!(app.change_lists_for_repo(&b).len(), 3);
    assert_eq!(
        app.change_lists_for_repo(&b)[0].files,
        [b.join("src/main.rs")]
    );
    let _ = std::fs::remove_dir_all(a.parent().unwrap());
}
