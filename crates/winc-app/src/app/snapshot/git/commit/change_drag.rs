//! Changelist gestures go through the same pointer hit tests as the rendered sidebar.
use super::*;
use winit::keyboard::ModifiersState;

fn at(app: &App, target: CommitTarget) -> (f32, f32) {
    let rect = app
        .hits
        .commit
        .iter()
        .filter(|(_, t)| *t == target)
        .map(|(r, _)| r)
        .max_by(|a, b| a.w.total_cmp(&b.w))
        .expect("visible sidebar row");
    (rect.x + rect.w * 0.55, rect.y + rect.h / 2.0)
}

fn file(app: &App, path: &Path) -> CommitTarget {
    let index = app
        .git
        .status
        .as_ref()
        .unwrap()
        .entries
        .iter()
        .position(|e| e.path == path)
        .unwrap();
    CommitTarget::File(index)
}

fn left(app: &mut App, target: CommitTarget, modifiers: ModifiersState) {
    let point = at(app, target);
    app.pointer.modifiers = modifiers;
    app.pointer.last_click = None;
    click(app, point);
    app.pointer.modifiers = ModifiersState::empty();
    paint(app);
}

fn start(app: &mut App, target: CommitTarget) {
    let (x, y) = at(app, target);
    app.pointer.last_click = None;
    app.on_mouse_move(x, y);
    app.on_mouse_down(MouseButton::Left);
}

#[test]
fn shift_range_drags_as_one_without_touching_checkboxes_or_git() {
    let Some((mut app, root)) = git_app("git-changelist-shift-drag", false) else {
        return;
    };
    // Ensure a mix of staged and unstaged tracked files, and leave one file unchecked.
    let extra = root.join("src/new.rs");
    git_in(&root, &["add", "src/new.rs"]);
    std::fs::write(root.join("Cargo.toml"), "changed\n").unwrap();
    app.git_refresh();
    app.run_action(Action::ShowCommit);
    app.new_change_list(root.clone(), "config", vec![]);
    paint(&mut app);
    let group = CommitTarget::Group(CommitGroup::List(0));
    left(&mut app, group, ModifiersState::empty());
    let status = app.git.status.as_ref().unwrap().clone();
    let files: Vec<_> = app
        .commit_files()
        .into_iter()
        .filter(|p| {
            status
                .entries
                .iter()
                .any(|e| &e.path == p && CommitGroup::Changes.holds(e, false))
        })
        .collect();
    assert!(files.len() >= 3);
    app.set_commit_checked(std::slice::from_ref(&extra), false);
    let checks = |app: &App| {
        status
            .entries
            .iter()
            .map(|e| app.git.commit.checked(e))
            .collect::<Vec<_>>()
    };
    let before = checks(&app);
    let git_state = || {
        std::process::Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(["status", "--porcelain=v1", "-z"])
            .output()
            .unwrap()
            .stdout
    };
    let git_before = git_state();
    let (a, b) = (file(&app, &files[0]), file(&app, files.last().unwrap()));
    left(&mut app, a, ModifiersState::empty());
    left(&mut app, b, ModifiersState::SHIFT);
    assert_eq!(app.commit_selection(), files);
    // Merely pressing an already-selected row must not collapse the group.
    start(&mut app, b);
    assert_eq!(app.commit_selection(), files);
    let (x, y) = at(&app, group);
    app.on_mouse_move(x, y);
    assert_eq!(app.change_drop_group(), Some(CommitGroup::List(0)));
    app.on_mouse_up(MouseButton::Left);
    assert_eq!(app.git.commit.lists()[0].files, files);
    assert!(app.git.commit.group_collapsed(CommitGroup::List(0)));
    assert_eq!(checks(&app), before);
    assert_eq!(git_state(), git_before);
    // Open the destination. A click on a selected file with no drag collapses the range;
    // Cmd/Ctrl builds a disjoint selection, and dropping outside the sidebar cancels.
    paint(&mut app);
    left(&mut app, group, ModifiersState::empty());
    left(&mut app, a, ModifiersState::empty());
    assert_eq!(app.commit_selection(), files[..1]);
    left(&mut app, b, command_modifiers());
    let selected = app.commit_selection();
    assert_eq!(selected, [files[0].clone(), files.last().unwrap().clone()]);
    start(&mut app, a);
    app.on_mouse_move(0., 0.);
    assert_eq!(app.change_drop_group(), None);
    app.on_mouse_up(MouseButton::Left);
    assert_eq!(app.git.commit.lists()[0].files, files);
    paint(&mut app);
    start(&mut app, a);
    let (x, y) = at(&app, CommitTarget::Group(CommitGroup::Changes));
    app.on_mouse_move(x, y);
    app.on_mouse_up(MouseButton::Left);
    assert_eq!(app.git.commit.lists()[0].files.len(), files.len() - 2);
    assert_eq!(app.commit_selection(), selected);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn inactive_repo_drag_activates_source_and_rejects_other_repository() {
    let Some((mut app, a, b)) = super::others::two_repositories("git-changelist-other-drag", false)
    else {
        return;
    };
    app.run_action(Action::ShowCommit);
    app.new_change_list(b.clone(), "only-b", vec![]);
    paint(&mut app);
    let main = b.join("src/main.rs");
    let index = app
        .other_status(1, |_, s| s.entries.iter().position(|e| e.path == main))
        .flatten()
        .unwrap();
    start(&mut app, CommitTarget::OtherFile(1, index));
    assert_eq!(
        app.git.root.as_ref(),
        Some(&a),
        "a simple preview must not switch repositories"
    );
    let (x, y) = app.mouse_position();
    app.on_mouse_move(x + 7., y);
    assert_eq!(app.git.root.as_ref(), Some(&b));
    paint(&mut app);
    let (x, y) = at(
        &app,
        CommitTarget::OtherGroup(0, crate::app::OtherGroup::Changes),
    );
    app.on_mouse_move(x, y);
    assert_eq!(app.change_drop_group(), None);
    let group = CommitTarget::Group(CommitGroup::List(0));
    let (x, y) = at(&app, group);
    app.on_mouse_move(x, y);
    assert_eq!(app.change_drop_group(), Some(CommitGroup::List(0)));
    app.on_mouse_up(MouseButton::Left);
    assert_eq!(app.git.commit.lists()[0].files, [main]);
    let _ = std::fs::remove_dir_all(a.parent().unwrap());
}

#[test]
fn dragging_to_sidebar_edge_reaches_an_offscreen_list_and_escape_cancels() {
    let Some((mut app, root)) = git_app("git-change-drag-scroll", false) else {
        return;
    };
    for i in 0..70 {
        std::fs::write(root.join(format!("file-{i:02}")), "change\n").unwrap();
    }
    git_in(&root, &["add", "-A"]);
    app.git_refresh();
    app.run_action(Action::ShowCommit);
    app.new_change_list(root.clone(), "offscreen", vec![]);
    paint(&mut app);
    let first = app.commit_files()[0].clone();
    let source = file(&app, &first);
    let group = CommitTarget::Group(CommitGroup::List(0));
    assert!(!app.hits.commit.iter().any(|(_, t)| *t == group));
    start(&mut app, source);
    let list = app.commit_parts().list;
    app.on_mouse_move(list.x + list.w * 0.55, list.bottom() - 1.);
    assert!(app.drag_autoscrolling());
    assert!(app.git.commit.scroll > 0.);
    for _ in 0..100 {
        app.pointer.drag_scrolled_at =
            Some(std::time::Instant::now() - std::time::Duration::from_millis(100));
        app.continue_drag_scroll();
        paint(&mut app);
        if app
            .hits
            .commit
            .iter()
            .any(|(r, t)| *t == group && r.h >= 12.)
        {
            break;
        }
    }
    let (x, y) = at(&app, group);
    app.on_mouse_move(x, y);
    assert_eq!(app.change_drop_group(), Some(CommitGroup::List(0)));
    app.finish_change_drag(false);
    app.on_mouse_up(MouseButton::Left);
    assert!(app.git.commit.lists()[0].files.is_empty());
    assert!(!app.drag_autoscrolling());
    let _ = std::fs::remove_dir_all(root);
}
