//! Dragging commit rows moves list metadata only; checkbox selection remains independent.
use super::*;
use crate::app::Drag;

/// Paths survive status refreshes and row reordering. A click in a multi-selection is
/// collapsed on release, not on press: until the threshold is crossed it might be a drag.
pub(super) struct ChangeDrag {
    root: PathBuf,
    paths: Vec<PathBuf>,
    click: Option<PathBuf>,
    /// For a plain press on a file in an inactive repository: keep normal preview
    /// behavior on click and activate its repository only after a real drag starts.
    activate: bool,
}

impl App {
    /// Real mouse presses only. Other callers of `press_commit` (e.g. keyboard and
    /// accessibility actions) must not arm a drag or wait for mouse-up.
    pub(in crate::app) fn press_commit_pointer(&mut self, target: CommitTarget) {
        if self.git.commit.staging() || self.git.commit.hits_generation != self.git.generation {
            return self.press_commit(target);
        }
        if let CommitTarget::OtherFile(repo, index) = target {
            return self.press_other_drag_file(repo, index);
        }
        let CommitTarget::File(index) = target else {
            return self.press_commit(target);
        };
        let Some(entry) = self.commit_entry(index) else {
            return;
        };
        if !CommitGroup::Changes.holds(entry, false) {
            return self.press_commit(target);
        }
        let path = entry.path.clone();
        let keep = !self.command_held()
            && !self.pointer.modifiers.shift_key()
            && self.commit_multi_selected()
            && self.commit_is_selected(&path);
        if keep {
            self.focus = Focus::CommitList;
        } else {
            self.press_commit(target);
        }
        if self.focus == Focus::CommitList
            && self.commit_is_selected(&path)
            && let Some(root) = self.git.root.clone()
        {
            let paths = if self.commit_multi_selected() {
                self.commit_selection()
            } else {
                vec![path.clone()]
            };
            self.arm_change_drag(root, paths, keep.then_some(path), false);
        }
    }

    fn arm_change_drag(
        &mut self,
        root: PathBuf,
        paths: Vec<PathBuf>,
        click: Option<PathBuf>,
        activate: bool,
    ) {
        if paths.is_empty() {
            return;
        }
        self.git.commit.change_drag = Some(ChangeDrag {
            root,
            paths,
            click,
            activate,
        });
        self.pointer.drag = Drag::ChangeFiles {
            from: self.pointer.mouse,
            moving: false,
        };
    }

    /// Other repositories have a single-file preview. On the first modified click,
    /// promote the repository and carry over the prior single selection as the anchor.
    fn press_other_drag_file(&mut self, repo: usize, index: usize) {
        let target = CommitTarget::OtherFile(repo, index);
        let Some((root, path, movable)) = self
            .other_status(repo, |root, status| {
                let entry = status.entries.get(index)?;
                Some((
                    root.to_owned(),
                    entry.path.clone(),
                    CommitGroup::Changes.holds(entry, false),
                ))
            })
            .flatten()
        else {
            return;
        };
        if !movable {
            return self.press_commit(target);
        }
        if !self.command_held() && !self.pointer.modifiers.shift_key() {
            self.press_commit(target);
            if self.focus == Focus::CommitList {
                self.arm_change_drag(root, vec![path], None, true);
            }
            return;
        }

        let anchor = self
            .git
            .commit
            .other_selected
            .as_ref()
            .filter(|(previous, _)| *previous == root)
            .map(|(_, path)| path.clone());
        self.press_other(CommitTarget::OtherRepository(repo));
        if self.git.root.as_ref() != Some(&root) {
            return;
        }
        if let Some(anchor) = anchor {
            self.select_commit_files(vec![anchor]);
        }
        if self.command_held() {
            self.toggle_commit_selected(path.clone(), None);
        } else {
            self.select_commit_range(&path);
        }
        if self.commit_is_selected(&path) {
            self.arm_change_drag(root, self.commit_selection(), None, false);
        }
        self.request_redraw();
    }

    pub(in crate::app) fn move_change_drag(
        &mut self,
        (x, y): (f32, f32),
        from: (f32, f32),
        moving: bool,
    ) {
        if !moving && (x - from.0).abs().max((y - from.1).abs()) <= 4.0 {
            return;
        }
        if !moving {
            let Some(mut drag) = self.git.commit.change_drag.take() else {
                self.pointer.drag = Drag::None;
                return;
            };
            if drag.activate {
                let Some(repo) = self.git.repositories.iter().position(|r| r == &drag.root) else {
                    self.pointer.drag = Drag::None;
                    return;
                };
                self.press_other(CommitTarget::OtherRepository(repo));
                self.select_commit_files(drag.paths.clone());
                drag.activate = false;
            }
            self.git.commit.change_drag = Some(drag);
            self.pointer.drag = Drag::ChangeFiles { from, moving: true };
            self.pointer.last_click = None;
        }
        if let Some(edge) = self.change_drag_edge() {
            let step = self.drag_scroll_lines(edge.abs()) * COMMIT_ROW;
            let max = self.commit_max_scroll();
            self.git.commit.scroll = (self.git.commit.scroll + step.copysign(edge)).clamp(0.0, max);
        } else {
            self.pointer.drag_scrolled_at = None;
        }
        self.request_redraw();
        self.update_cursor_icon();
    }

    /// The tree can be much taller than its viewport. Holding a drag inside the top
    /// or bottom half-row keeps scrolling even if the pointer stops moving.
    pub(in crate::app) fn change_drag_edge(&self) -> Option<f32> {
        if !matches!(self.pointer.drag, Drag::ChangeFiles { moving: true, .. })
            || !self.commit_shown()
            || self.git.commit.staging()
            || self.git.root.as_ref()? != &self.git.commit.change_drag.as_ref()?.root
            || self.modal_open()
            || self.settings.open
            || self.overlays.form_dialog.is_some()
            || self.overlays.picker.open
        {
            return None;
        }
        let list = self.commit_parts().list;
        let (x, y) = self.pointer.mouse;
        if !list.contains(x, y) {
            return None;
        }
        let inset = (COMMIT_ROW * 0.5).min(list.h * 0.25);
        let top = (y - list.y) / inset;
        let bottom = (list.bottom() - y) / inset;
        if top < 1.0 && self.git.commit.scroll > 0.0 {
            Some(-(1.0 - top) * 3.0)
        } else if bottom < 1.0 && self.git.commit.scroll < self.commit_max_scroll() {
            Some((1.0 - bottom) * 3.0)
        } else {
            None
        }
    }

    /// Resolve against the visible hit table, never a raw row number remembered at
    /// press time. Other repositories, action buttons outside the list, and Git staging
    /// are not valid destinations. Header checkboxes count as their containing header.
    pub(crate) fn change_drop_group(&self) -> Option<CommitGroup> {
        if !matches!(self.pointer.drag, Drag::ChangeFiles { moving: true, .. })
            || !self.commit_shown()
            || self.git.commit.staging()
            || self.modal_open()
            || self.settings.open
            || self.overlays.form_dialog.is_some()
            || self.overlays.picker.open
            || self.git.commit.hits_generation != self.git.generation
            || self.git.commit.hits_layout != self.git.commit.layout
            || self.git.root.as_ref()? != &self.git.commit.change_drag.as_ref()?.root
        {
            return None;
        }
        let (x, y) = self.pointer.mouse;
        if !self.commit_parts().list.contains(x, y) {
            return None;
        }
        let group = match crate::layout::hit(&self.hits.commit, x, y)? {
            CommitTarget::Group(group)
            | CommitTarget::GroupCheck(group)
            | CommitTarget::GroupRevert(group) => group,
            CommitTarget::Sticky(row, _) => match self.commit_rows().get(row)? {
                CommitRow::Group(group) => *group,
                _ => return None,
            },
            _ => return None,
        };
        match group {
            CommitGroup::Changes => Some(group),
            CommitGroup::List(i) if usize::from(i) < self.git.commit.lists().len() => Some(group),
            _ => None,
        }
    }

    pub(in crate::app) fn finish_change_drag(&mut self, accept: bool) {
        let Drag::ChangeFiles { moving, .. } = self.pointer.drag else {
            return;
        };
        let drop = accept.then(|| self.change_drop_group()).flatten();
        self.pointer.drag = Drag::None;
        self.pointer.drag_scrolled_at = None;
        if let Some(drag) = self.git.commit.change_drag.take()
            && self.git.root.as_ref() == Some(&drag.root)
            && accept
        {
            if let Some(group) = drop {
                let list = match group {
                    CommitGroup::List(i) => Some(i),
                    _ => None,
                };
                self.move_to_change_list(&drag.paths, list);
                // The previous selected row's group is no longer the source group.
                self.select_commit_files(drag.paths);
            } else if !moving
                && let Some(path) = drag.click
                && let Some(index) = self
                    .git
                    .status
                    .as_ref()
                    .and_then(|s| s.entries.iter().position(|e| e.path == path))
            {
                self.press_commit(CommitTarget::File(index));
            }
        }
        self.update_cursor_icon();
        self.request_redraw();
    }
}
