use std::{fs, io, path::PathBuf};

use crate::{
    diff_list::DiffList,
    model::{AppExit, DiffKind, DiffRow, LineStore, MergeChoice},
};

pub struct App {
    pub left_path: PathBuf,
    pub right_path: PathBuf,
    pub output_path: PathBuf,
    pub line_store: LineStore,
    pub rows: Vec<DiffRow>,
    pub diff_list: DiffList,
    pub selected: usize,
    pub scroll: usize,
    pub viewport_rows: usize,
    keep_trailing_newline: bool,
    pub status: String,
}

impl App {
    pub fn new(
        left_path: PathBuf,
        right_path: PathBuf,
        output_path: PathBuf,
        line_store: LineStore,
        rows: Vec<DiffRow>,
        diff_list: DiffList,
        keep_trailing_newline: bool,
    ) -> Self {
        Self {
            left_path,
            right_path,
            output_path,
            line_store,
            rows,
            diff_list,
            selected: 0,
            scroll: 0,
            viewport_rows: 1,
            keep_trailing_newline,
            status: "Use j/k to move, h/l choose side, w write, q quit".to_string(),
        }
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn move_up(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if self.selected + 1 < self.len() {
            self.selected += 1;
        }
    }

    pub fn page_up(&mut self, size: usize) {
        if self.len() == 0 {
            return;
        }
        let step = size.max(1);
        self.selected = self.selected.saturating_sub(step);
    }

    pub fn page_down(&mut self, size: usize) {
        if self.len() == 0 {
            return;
        }
        let step = size.max(1);
        self.selected = (self.selected + step).min(self.len() - 1);
    }

    pub fn jump_top(&mut self) {
        self.selected = 0;
    }

    pub fn jump_bottom(&mut self) {
        if self.len() > 0 {
            self.selected = self.len() - 1;
        }
    }

    pub fn select_left(&mut self) {
        if let Some(row) = self.rows.get_mut(self.selected) {
            if row.is_conflict() {
                row.choose_left();
            }
        }
    }

    pub fn select_right(&mut self) {
        if let Some(row) = self.rows.get_mut(self.selected) {
            if row.is_conflict() {
                row.choose_right();
            }
        }
    }

    pub fn select_both(&mut self) {
        if let Some(row) = self.rows.get_mut(self.selected) {
            if row.is_conflict() {
                row.choose_both();
            }
        }
    }

    fn jump_to_diff(&mut self, diff_idx: usize) {
        if let Some(diff) = self.diff_list.get(diff_idx) {
            self.selected = diff.range.dbegin.min(self.rows.len().saturating_sub(1));
        }
    }

    pub fn next_conflict(&mut self) {
        if self.rows.is_empty() || self.diff_list.first_significant().is_none() {
            return;
        }

        let target = if let Some(current) = self.diff_list.line_to_diff(self.selected) {
            self.diff_list
                .next_significant(current)
                .or_else(|| self.diff_list.first_significant())
        } else {
            self.diff_list
                .next_significant_from_line(self.selected)
                .or_else(|| self.diff_list.first_significant())
        };

        if let Some(diff_idx) = target {
            self.jump_to_diff(diff_idx);
        }
    }

    pub fn prev_conflict(&mut self) {
        if self.rows.is_empty() || self.diff_list.last_significant().is_none() {
            return;
        }

        let target = if let Some(current) = self.diff_list.line_to_diff(self.selected) {
            self.diff_list
                .prev_significant(current)
                .or_else(|| self.diff_list.last_significant())
        } else {
            self.diff_list
                .prev_significant_from_line(self.selected)
                .or_else(|| self.diff_list.last_significant())
        };

        if let Some(diff_idx) = target {
            self.jump_to_diff(diff_idx);
        }
    }

    pub fn conflict_count(&self) -> usize {
        self.diff_list.significant_count()
    }

    pub fn ensure_visible(&mut self, viewport_rows: usize) {
        if viewport_rows == 0 {
            self.scroll = self.selected;
            return;
        }

        if self.selected < self.scroll {
            self.scroll = self.selected;
        }

        if self.selected >= self.scroll + viewport_rows {
            self.scroll = self.selected + 1 - viewport_rows;
        }
    }

    fn left_text_by_index(&self, idx: usize) -> Option<&str> {
        self.line_store.left.get(idx).map(|s| s.as_ref())
    }

    fn right_text_by_index(&self, idx: usize) -> Option<&str> {
        self.line_store.right.get(idx).map(|s| s.as_ref())
    }

    pub fn row_left_text(&self, row: &DiffRow) -> Option<&str> {
        row.left_idx.and_then(|idx| self.left_text_by_index(idx))
    }

    pub fn row_right_text(&self, row: &DiffRow) -> Option<&str> {
        row.right_idx.and_then(|idx| self.right_text_by_index(idx))
    }

    fn append_row_output(&self, row: &DiffRow, out_lines: &mut Vec<String>) {
        match row.kind {
            DiffKind::Equal => {
                if let Some(left) = self.row_left_text(row) {
                    out_lines.push(left.to_string());
                }
            }
            DiffKind::Replace => match row.choice {
                MergeChoice::Left => {
                    if let Some(left) = self.row_left_text(row) {
                        out_lines.push(left.to_string());
                    }
                }
                MergeChoice::Right => {
                    if let Some(right) = self.row_right_text(row) {
                        out_lines.push(right.to_string());
                    }
                }
                MergeChoice::Both => {
                    if let Some(left) = self.row_left_text(row) {
                        out_lines.push(left.to_string());
                    }
                    if let Some(right) = self.row_right_text(row) {
                        out_lines.push(right.to_string());
                    }
                }
            },
            DiffKind::LeftOnly => match row.choice {
                MergeChoice::Left | MergeChoice::Both => {
                    if let Some(left) = self.row_left_text(row) {
                        out_lines.push(left.to_string());
                    }
                }
                MergeChoice::Right => {}
            },
            DiffKind::RightOnly => match row.choice {
                MergeChoice::Right | MergeChoice::Both => {
                    if let Some(right) = self.row_right_text(row) {
                        out_lines.push(right.to_string());
                    }
                }
                MergeChoice::Left => {}
            },
        }
    }

    fn row_output_len(row: &DiffRow) -> usize {
        match row.kind {
            DiffKind::Equal => usize::from(row.left_idx.is_some()),
            DiffKind::Replace => match row.choice {
                MergeChoice::Left => usize::from(row.left_idx.is_some()),
                MergeChoice::Right => usize::from(row.right_idx.is_some()),
                MergeChoice::Both => {
                    usize::from(row.left_idx.is_some()) + usize::from(row.right_idx.is_some())
                }
            },
            DiffKind::LeftOnly => match row.choice {
                MergeChoice::Left | MergeChoice::Both => usize::from(row.left_idx.is_some()),
                MergeChoice::Right => 0,
            },
            DiffKind::RightOnly => match row.choice {
                MergeChoice::Right | MergeChoice::Both => usize::from(row.right_idx.is_some()),
                MergeChoice::Left => 0,
            },
        }
    }

    pub fn build_output_lines(&self) -> Vec<String> {
        let mut out_lines = Vec::new();
        for row in &self.rows {
            self.append_row_output(row, &mut out_lines);
        }
        out_lines
    }

    pub fn selected_output_anchor(&self) -> usize {
        if self.rows.is_empty() {
            return 0;
        }

        let mut out_idx = 0usize;
        for (idx, row) in self.rows.iter().enumerate() {
            let row_len = Self::row_output_len(row);
            if idx == self.selected {
                return if row_len > 0 {
                    out_idx
                } else {
                    out_idx.saturating_sub(1)
                };
            }
            out_idx += row_len;
        }

        out_idx.saturating_sub(1)
    }

    pub fn build_output(&self) -> String {
        let out_lines = self.build_output_lines();
        let mut output = out_lines.join("\n");
        if self.keep_trailing_newline && !out_lines.is_empty() {
            output.push('\n');
        }
        output
    }

    pub fn save_and_exit(&mut self) -> io::Result<AppExit> {
        let output = self.build_output();
        fs::write(&self.output_path, output)?;
        Ok(AppExit::Saved(self.output_path.clone()))
    }
}

#[cfg(test)]
mod tests {
    use std::{path::PathBuf, sync::Arc};

    use crate::{
        diff_list::{DiffList, DiffRange, OpType},
        model::{DiffKind, DiffRow, LineStore, MergeChoice},
    };

    use super::App;

    fn row(
        kind: DiffKind,
        left_idx: Option<usize>,
        right_idx: Option<usize>,
        choice: MergeChoice,
    ) -> DiffRow {
        DiffRow {
            left_idx,
            right_idx,
            kind,
            choice,
        }
    }

    fn line_store(left: &[&str], right: &[&str]) -> LineStore {
        LineStore {
            left: left
                .iter()
                .map(|line| Arc::<str>::from(*line))
                .collect::<Vec<_>>(),
            right: right
                .iter()
                .map(|line| Arc::<str>::from(*line))
                .collect::<Vec<_>>(),
        }
    }

    fn make_diff_list(ranges: &[(usize, usize, OpType)]) -> DiffList {
        let mut list = DiffList::new();
        for (dbegin, dend, op) in ranges {
            list.push(DiffRange {
                begin: [0, 0],
                len: [0, 0],
                dbegin: *dbegin,
                dend: *dend,
                op: *op,
            });
        }
        list.construct_significant_chain();
        list
    }

    fn app_with_rows(
        rows: Vec<DiffRow>,
        store: LineStore,
        diff_list: DiffList,
        keep_trailing_newline: bool,
    ) -> App {
        App::new(
            PathBuf::from("left.txt"),
            PathBuf::from("right.txt"),
            PathBuf::from("out.txt"),
            store,
            rows,
            diff_list,
            keep_trailing_newline,
        )
    }

    #[test]
    fn build_output_lines_respects_choices() {
        let app = app_with_rows(
            vec![
                row(DiffKind::Equal, Some(0), Some(0), MergeChoice::Left),
                row(DiffKind::Replace, Some(1), Some(1), MergeChoice::Right),
                row(DiffKind::LeftOnly, Some(2), None, MergeChoice::Right),
                row(DiffKind::RightOnly, None, Some(2), MergeChoice::Right),
                row(DiffKind::Replace, Some(3), Some(3), MergeChoice::Both),
            ],
            line_store(
                &["same", "old", "drop-me", "left-both"],
                &["same", "new", "add-me", "right-both"],
            ),
            make_diff_list(&[
                (1, 1, OpType::Diff),
                (2, 3, OpType::Diff),
                (4, 4, OpType::Diff),
            ]),
            false,
        );

        assert_eq!(
            app.build_output_lines(),
            vec![
                "same".to_string(),
                "new".to_string(),
                "add-me".to_string(),
                "left-both".to_string(),
                "right-both".to_string(),
            ]
        );
    }

    #[test]
    fn selected_output_anchor_tracks_visible_context() {
        let mut app = app_with_rows(
            vec![
                row(DiffKind::Equal, Some(0), Some(0), MergeChoice::Left),
                row(DiffKind::LeftOnly, Some(1), None, MergeChoice::Right),
                row(DiffKind::RightOnly, None, Some(1), MergeChoice::Right),
            ],
            line_store(&["a", "dropped"], &["a", "b"]),
            make_diff_list(&[(1, 2, OpType::Diff)]),
            false,
        );

        app.selected = 1;
        assert_eq!(app.selected_output_anchor(), 0);

        app.selected = 2;
        assert_eq!(app.selected_output_anchor(), 1);
    }

    #[test]
    fn conflict_navigation_uses_diff_ranges() {
        let mut app = app_with_rows(
            vec![
                row(DiffKind::Equal, Some(0), Some(0), MergeChoice::Left),
                row(DiffKind::Replace, Some(1), Some(1), MergeChoice::Right),
                row(DiffKind::Replace, Some(2), Some(2), MergeChoice::Right),
                row(DiffKind::Equal, Some(3), Some(3), MergeChoice::Left),
                row(DiffKind::RightOnly, None, Some(4), MergeChoice::Right),
            ],
            line_store(&["a", "b", "c", "d"], &["a", "x", "y", "d", "e"]),
            make_diff_list(&[(1, 2, OpType::Diff), (4, 4, OpType::RightOnly)]),
            false,
        );

        app.selected = 0;
        app.next_conflict();
        assert_eq!(app.selected, 1);

        app.next_conflict();
        assert_eq!(app.selected, 4);

        app.next_conflict();
        assert_eq!(app.selected, 1);

        app.prev_conflict();
        assert_eq!(app.selected, 4);
    }

    #[test]
    fn build_output_keeps_trailing_newline_only_when_non_empty() {
        let app_non_empty = app_with_rows(
            vec![row(DiffKind::Equal, Some(0), Some(0), MergeChoice::Left)],
            line_store(&["line"], &["line"]),
            make_diff_list(&[]),
            true,
        );
        assert_eq!(app_non_empty.build_output(), "line\n");

        let app_empty = app_with_rows(vec![], line_store(&[], &[]), make_diff_list(&[]), true);
        assert_eq!(app_empty.build_output(), "");
    }
}
