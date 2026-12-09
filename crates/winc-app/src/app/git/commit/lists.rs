//! 自定义的更改列表：把「更改」一组里的文件分到自己起名的列表里，按仓库记在状态文件中。

use super::*;
use crate::app::input::context_menu::MenuEntry;
use winc_config::ChangeList;

impl CommitGroup {
    /// 自定义的更改列表最多这么多个。
    pub const MAX_LISTS: usize = 16;
    /// 组的个数。
    pub const COUNT: usize = 4 + CommitGroup::MAX_LISTS;

    /// 各组在列表中自上而下的顺序：自定义的更改列表排在「更改」之后。
    pub fn all() -> impl Iterator<Item = CommitGroup> {
        let lists = (0..CommitGroup::MAX_LISTS).map(|i| CommitGroup::List(i as u8));
        [
            CommitGroup::Conflicts,
            CommitGroup::Staged,
            CommitGroup::Changes,
        ]
        .into_iter()
        .chain(lists)
        .chain([CommitGroup::Untracked])
    }
}

impl CommitState {
    /// 第 `at` 个自定义更改列表删掉了：后面各个列表的收起状态往前挪一位。
    fn forget_list(&mut self, at: usize) {
        let from = CommitGroup::List(0).index() + at;
        if from < CommitGroup::COUNT {
            self.collapsed[from..].rotate_left(1);
            self.collapsed[CommitGroup::COUNT - 1] = false;
            self.collapsed_dirs[from..].rotate_left(1);
            self.collapsed_dirs[CommitGroup::COUNT - 1].clear();
        }
        self.layout += 1;
    }
}

impl App {
    /// 把当前仓库的自定义更改列表从状态文件里的记录取到提交视图中：换了仓库、改了列表之后调用。
    pub(in crate::app) fn sync_change_lists(&mut self) {
        let root = self.git.root.as_ref();
        let lists = root.and_then(|root| {
            let repos = self.state.change_lists.iter();
            repos.clone().find(|(repo, _)| repo == root)
        });
        let lists = lists.map(|(_, lists)| lists.clone()).unwrap_or_default();
        self.git.commit.set_lists(lists);
        self.git.commit.list_membership = self
            .state
            .change_lists
            .iter()
            .map(|(root, lists)| {
                let mut by_path = HashMap::new();
                for (i, list) in lists.iter().take(CommitGroup::MAX_LISTS).enumerate() {
                    for path in &list.files {
                        by_path.entry(path.clone()).or_insert(i as u8);
                    }
                }
                (root.clone(), by_path)
            })
            .collect();
        *self.git.commit.other_rows.borrow_mut() = None;
    }

    /// 修改根目录为 `root` 的仓库的自定义更改列表并记到状态文件里。
    ///
    /// 状态文件由各个窗口共用，`change` 拿到的是文件里现在的列表，顺序可能已经和这个窗口里
    /// 显示的不同：列表按名称找，不按位置。
    fn update_change_lists(
        &mut self,
        root: PathBuf,
        change: impl FnOnce(&mut Vec<ChangeList>) + Clone + Send + 'static,
    ) {
        self.update_state(move |state| {
            let repos = &mut state.change_lists;
            let at = repos.iter().position(|(repo, _)| *repo == root);
            let at = at.unwrap_or_else(|| {
                repos.push((root, Vec::new()));
                repos.len() - 1
            });
            change(&mut repos[at].1);
            if repos[at].1.is_empty() {
                repos.remove(at);
            }
        });
        self.sync_change_lists();
        self.request_redraw();
    }

    /// `paths` 里可以归入自定义更改列表的文件：勾选式下「更改」一组（含已在自定义列表里）的。
    fn change_list_paths(&self, paths: &[PathBuf]) -> Vec<PathBuf> {
        let Some(status) = self.git.status.as_ref() else {
            return Vec::new();
        };
        if self.git.commit.staging() {
            return Vec::new();
        }
        let movable = |path: &&PathBuf| {
            let entry = status.entries.iter().find(|e| e.path == **path);
            entry.is_some_and(|e| CommitGroup::Changes.holds(e, false))
        };
        paths.iter().filter(movable).cloned().collect()
    }

    /// 文件菜单里的「移到更改列表」子菜单：默认的「更改」、各个自定义列表、新建更改列表；
    /// `paths` 里没有可以移动的文件时没有这一项。
    pub(in crate::app) fn change_list_menu(&self, paths: &[PathBuf]) -> Option<MenuEntry> {
        let paths = self.change_list_paths(paths);
        if paths.is_empty() {
            return None;
        }
        let status = self.git.status.as_ref()?;
        let commit = &self.git.commit;
        // 这些文件已经都在某一个列表里时，那一项灰显。
        let current = |path: &PathBuf| {
            let entry = status.entries.iter().find(|e| e.path == *path);
            entry.and_then(|e| commit.list_of(e))
        };
        let first = current(&paths[0]);
        let all_in = paths.iter().all(|p| current(p) == first).then_some(first);
        let mut items = vec![MenuEntry::Item(
            MenuCommand::CommitMoveToList(None),
            all_in != Some(None),
        )];
        for i in 0..commit.lists().len().min(CommitGroup::MAX_LISTS) {
            let list = Some(i as u8);
            let command = MenuCommand::CommitMoveToList(list);
            items.push(MenuEntry::Item(command, all_in != Some(list)));
        }
        let room = commit.lists().len() < CommitGroup::MAX_LISTS;
        items.extend([
            MenuEntry::Separator,
            MenuEntry::Item(MenuCommand::CommitNewList, room),
        ]);
        let title = t!("menu-commit-move-to-list").to_owned();
        Some(MenuEntry::Submenu(title, items))
    }

    /// 活动列表只接收新出现的已跟踪改动。标记活动列表时已有的默认改动、手动移回默认的文件留在原处。
    fn current_change_paths(&self) -> Vec<PathBuf> {
        self.git
            .status
            .iter()
            .flat_map(|s| &s.entries)
            .filter(|e| CommitGroup::Changes.holds(e, false))
            .map(|e| e.path.clone())
            .collect()
    }

    fn activate_change_list(&mut self, root: PathBuf, name: Option<String>) {
        let visible = self.current_change_paths();
        self.update_change_lists(root, move |lists| {
            if name
                .as_ref()
                .is_some_and(|n| !lists.iter().any(|l| &l.name == n))
            {
                return;
            }
            let assigned: HashSet<&PathBuf> = lists.iter().flat_map(|l| &l.files).collect();
            let mut keep: Vec<PathBuf> = visible
                .into_iter()
                .filter(|p| !assigned.contains(p))
                .collect();
            keep.sort_unstable();
            for list in lists {
                list.keep_in_default = if Some(&list.name) == name.as_ref() {
                    Some(std::mem::take(&mut keep))
                } else {
                    None
                };
            }
        });
    }

    /// 一份新的、完整的 git status 到达：仅更新列表元数据，绝不修改 Git 或项目文件。
    pub(in crate::app) fn route_new_changes(&mut self) {
        if !self
            .git
            .commit
            .lists()
            .iter()
            .any(|l| l.keep_in_default.is_some())
            || !self.git.status.as_ref().is_some_and(|s| !s.truncated)
        {
            return;
        }
        let visible = self.current_change_paths();
        let classify = move |lists: &[ChangeList]| {
            let index = lists.iter().position(|l| l.keep_in_default.is_some())?;
            let keep = lists[index].keep_in_default.as_ref()?;
            let assigned: HashSet<&PathBuf> = lists.iter().flat_map(|l| &l.files).collect();
            let known: HashSet<&PathBuf> = keep.iter().collect();
            let (mut remaining, incoming): (Vec<_>, Vec<_>) = visible
                .iter()
                .filter(|p| !assigned.contains(*p))
                .cloned()
                .partition(|p| known.contains(p));
            remaining.sort_unstable();
            (remaining != *keep || !incoming.is_empty()).then_some((index, remaining, incoming))
        };
        if classify(self.git.commit.lists()).is_none() {
            return;
        }
        let Some(root) = self.git.root.clone() else {
            return;
        };
        self.update_change_lists(root, move |lists| {
            if let Some((index, keep, incoming)) = classify(lists) {
                lists[index].files.extend(incoming);
                lists[index].keep_in_default = Some(keep);
            }
        });
    }

    /// 菜单始终按仓库和名称校验，避免窗口里弹着菜单时状态更新导致误操作。
    pub(in crate::app) fn named_group(
        &self,
        repo: &Path,
        name: Option<&str>,
    ) -> Option<CommitGroup> {
        if self.git.root.as_deref() != Some(repo) || self.git.commit.staging() {
            return None;
        }
        match name {
            None => Some(CommitGroup::Changes),
            Some(name) => self
                .git
                .commit
                .lists()
                .iter()
                .take(CommitGroup::MAX_LISTS)
                .position(|l| l.name == name)
                .map(|i| CommitGroup::List(i as u8)),
        }
    }

    pub(in crate::app) fn change_list_members(&self, group: CommitGroup) -> Vec<PathBuf> {
        let Some(status) = self.git.status.as_ref() else {
            return Vec::new();
        };
        self.commit_rows()
            .group(group)
            .iter()
            .filter_map(|&i| status.entries.get(i))
            .map(|e| e.path.clone())
            .collect()
    }

    pub(in crate::app) fn is_active_change_list(&self, name: Option<&str>) -> bool {
        let active = self
            .git
            .commit
            .lists()
            .iter()
            .find(|l| l.keep_in_default.is_some());
        active.map(|l| l.name.as_str()) == name
    }

    /// 新建是同仓库的空列表，不是子列表，也不移动源列表里的文件。
    pub(in crate::app) fn change_list_group_menu(
        &self,
        repo: &Path,
        name: Option<&str>,
    ) -> Vec<MenuEntry> {
        let Some(group) = self.named_group(repo, name) else {
            return vec![];
        };
        let lists = self.git.commit.lists();
        let mut menu = vec![
            MenuEntry::Item(
                MenuCommand::CommitNewList,
                lists.len() < CommitGroup::MAX_LISTS,
            ),
            MenuEntry::Item(
                MenuCommand::CommitActivateList,
                self.git.status.is_some() && !self.is_active_change_list(name),
            ),
            MenuEntry::Item(MenuCommand::CommitRenameList, name.is_some()),
            MenuEntry::Item(MenuCommand::CommitDeleteList, name.is_some()),
        ];
        let paths = self.change_list_members(group);
        if !paths.is_empty() {
            let mut items = vec![MenuEntry::Item(
                MenuCommand::CommitMoveToList(None),
                name.is_some(),
            )];
            for (i, l) in lists.iter().take(CommitGroup::MAX_LISTS).enumerate() {
                items.push(MenuEntry::Item(
                    MenuCommand::CommitMoveToList(Some(i as u8)),
                    Some(l.name.as_str()) != name,
                ));
            }
            menu.extend([
                MenuEntry::Separator,
                MenuEntry::Item(MenuCommand::CommitCheck(true), true),
                MenuEntry::Item(MenuCommand::CommitCheck(false), true),
            ]);
            if items.len() > 1 {
                menu.push(MenuEntry::Submenu(
                    t!("menu-commit-move-to-list").to_owned(),
                    items,
                ));
            }
            menu.extend([
                MenuEntry::Separator,
                MenuEntry::Item(
                    MenuCommand::GitRollbackFile,
                    !self.git.commit.busy && self.git.branch.running.is_none(),
                ),
                MenuEntry::Item(
                    MenuCommand::GitStashFiles,
                    !self.git.commit.busy && self.git.branch.running.is_none(),
                ),
            ]);
        }
        menu
    }

    pub(in crate::app) fn run_change_list_group_command(
        &mut self,
        command: MenuCommand,
        repo: PathBuf,
        name: Option<String>,
    ) {
        let Some(group) = self.named_group(&repo, name.as_deref()) else {
            return;
        };
        match (command, group) {
            (MenuCommand::CommitNewList, _) => self.ask_new_change_list(Vec::new()),
            (MenuCommand::CommitActivateList, _) => self.activate_change_list(repo, name),
            (MenuCommand::CommitRenameList, CommitGroup::List(i)) => self.ask_rename_change_list(i),
            (MenuCommand::CommitDeleteList, CommitGroup::List(i)) => self.delete_change_list(i),
            _ => {
                let paths = self.change_list_members(group);
                if paths.is_empty() {
                    return;
                }
                match command {
                    MenuCommand::CommitCheck(on) => self.set_commit_checked(&paths, on),
                    MenuCommand::CommitMoveToList(list) => self.move_to_change_list(&paths, list),
                    MenuCommand::GitRollbackFile => self.confirm_commit_rollback(paths),
                    MenuCommand::GitStashFiles => self.ask_stash_files(paths),
                    _ => {}
                }
            }
        }
    }

    /// 把 `paths` 移到第 `list` 个自定义更改列表；`None` 是移回默认的「更改」。
    pub(in crate::app) fn move_to_change_list(&mut self, paths: &[PathBuf], list: Option<u8>) {
        let paths = self.change_list_paths(paths);
        let Some(root) = self.git.root.clone() else {
            return;
        };
        let name = match list {
            Some(i) => match self.git.commit.lists().get(usize::from(i)) {
                Some(list) => Some(list.name.clone()),
                None => return,
            },
            None => None,
        };
        if paths.is_empty() {
            return;
        }
        self.update_change_lists(root, move |lists| {
            let at = match &name {
                Some(name) => match lists.iter().position(|l| l.name == *name) {
                    Some(at) => Some(at),
                    None => return,
                },
                None => None,
            };
            for other in lists.iter_mut() {
                other.files.retain(|f| !paths.contains(f));
            }
            if let Some(at) = at {
                lists[at].files.extend(paths);
            } else if let Some(keep) = lists.iter_mut().find_map(|l| l.keep_in_default.as_mut()) {
                keep.extend(paths);
                keep.sort_unstable();
                keep.dedup();
            }
        });
    }

    /// 输入新的更改列表的名称；回车后新建并把 `paths` 移进去。
    pub(in crate::app) fn ask_new_change_list(&mut self, paths: Vec<PathBuf>) {
        let paths = self.change_list_paths(&paths);
        let Some(repo) = self.git.root.clone() else {
            return;
        };
        self.open_prompt(
            crate::app::PromptKind::NewChangeList { repo, paths },
            crate::field::TextField::default(),
        );
    }

    /// 在仓库 `repo` 里新建名为 `name` 的更改列表并把 `paths` 移进去；已有同名的列表时移进那一个。
    pub(in crate::app) fn new_change_list(
        &mut self,
        repo: PathBuf,
        name: &str,
        paths: Vec<PathBuf>,
    ) {
        let name = name.trim().to_owned();
        if name.is_empty() {
            return;
        }
        self.update_change_lists(repo, move |lists| {
            let at = lists.iter().position(|l| l.name == name);
            if at.is_none() && lists.len() >= CommitGroup::MAX_LISTS {
                return;
            }
            for other in lists.iter_mut() {
                other.files.retain(|f| !paths.contains(f));
            }
            match at {
                Some(at) => lists[at].files.extend(paths),
                None => lists.push(ChangeList {
                    name,
                    files: paths,
                    ..Default::default()
                }),
            }
        });
    }

    /// 输入第 `list` 个更改列表的新名称；输入框预填当前名称并已全选。
    pub(in crate::app) fn ask_rename_change_list(&mut self, list: u8) {
        let Some(old) = self.git.commit.lists().get(usize::from(list)) else {
            return;
        };
        let old = old.name.clone();
        let Some(repo) = self.git.root.clone() else {
            return;
        };
        let mut field = crate::field::TextField::default();
        field.set_text(&old);
        self.open_prompt(
            crate::app::PromptKind::RenameChangeList { repo, old },
            field,
        );
    }

    /// 把仓库 `repo` 里名为 `old` 的更改列表改名为 `name`；名称为空或已有同名的列表时不改。
    pub(in crate::app) fn rename_change_list(&mut self, repo: PathBuf, old: &str, name: &str) {
        let name = name.trim().to_owned();
        if name.is_empty() || name == old {
            return;
        }
        let old = old.to_owned();
        self.update_change_lists(repo, move |lists| {
            if lists.iter().any(|l| l.name == name) {
                return;
            }
            if let Some(list) = lists.iter_mut().find(|l| l.name == old) {
                list.name = name;
            }
        });
    }

    /// 删除第 `list` 个更改列表：里面的文件回到默认的「更改」。
    pub(in crate::app) fn delete_change_list(&mut self, list: u8) {
        let at = usize::from(list);
        let Some(name) = self.git.commit.lists().get(at).map(|l| l.name.clone()) else {
            return;
        };
        let Some(root) = self.git.root.clone() else {
            return;
        };
        self.git.commit.forget_list(at);
        self.update_change_lists(root, move |lists| {
            if let Some(i) = lists.iter().position(|l| l.name == name) {
                let removed = lists.remove(i);
                if let Some(keep) = lists.iter_mut().find_map(|l| l.keep_in_default.as_mut()) {
                    keep.extend(removed.files);
                    keep.sort_unstable();
                    keep.dedup();
                }
            }
        });
    }
}
