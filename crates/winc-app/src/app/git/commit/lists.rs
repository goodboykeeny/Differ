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

    /// 自定义更改列表标题行的菜单：重命名、删除。
    pub(in crate::app) fn change_list_group_menu(&self) -> Vec<MenuEntry> {
        vec![
            MenuEntry::Item(MenuCommand::CommitRenameList, true),
            MenuEntry::Item(MenuCommand::CommitDeleteList, true),
        ]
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
                None => lists.push(ChangeList { name, files: paths }),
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
        self.update_change_lists(root, move |lists| lists.retain(|l| l.name != name));
    }
}
