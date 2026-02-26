use std::{fs, io, path::Path, sync::Arc};

use imara_diff::{Algorithm, Diff, InternedInput};

use crate::{
    diff_list::{DiffList, DiffRange, OpType},
    model::{DiffKind, DiffRow, LineStore, MergeChoice},
};

pub struct FileInput {
    pub content: String,
    pub has_trailing_newline: bool,
}

pub struct DiffModel {
    pub line_store: LineStore,
    pub rows: Vec<DiffRow>,
    pub diff_list: DiffList,
}

pub fn read_file_input(path: &Path) -> io::Result<FileInput> {
    let content = fs::read_to_string(path)?;
    let has_trailing_newline = content.ends_with('\n');

    Ok(FileInput {
        content,
        has_trailing_newline,
    })
}

fn token_to_line(token: &str) -> Arc<str> {
    let without_lf = token.strip_suffix('\n').unwrap_or(token);
    let without_crlf = without_lf.strip_suffix('\r').unwrap_or(without_lf);
    Arc::<str>::from(without_crlf)
}

fn push_row(
    rows: &mut Vec<DiffRow>,
    kind: DiffKind,
    left_idx: Option<usize>,
    right_idx: Option<usize>,
) {
    let choice = match kind {
        DiffKind::Equal => MergeChoice::Left,
        DiffKind::Replace => MergeChoice::Right,
        DiffKind::LeftOnly => MergeChoice::Left,
        DiffKind::RightOnly => MergeChoice::Right,
    };

    rows.push(DiffRow {
        left_idx,
        right_idx,
        kind,
        choice,
    });
}

fn push_range(
    diff_list: &mut DiffList,
    begin_left: usize,
    begin_right: usize,
    len_left: usize,
    len_right: usize,
    row_begin: usize,
    row_end: usize,
) {
    if row_begin > row_end {
        return;
    }

    let op = if len_left > 0 && len_right > 0 {
        OpType::Diff
    } else if len_left > 0 {
        OpType::LeftOnly
    } else {
        OpType::RightOnly
    };

    diff_list.push(DiffRange {
        begin: [begin_left, begin_right],
        len: [len_left, len_right],
        dbegin: row_begin,
        dend: row_end,
        op,
    });
}

pub fn build_diff_model(left: &FileInput, right: &FileInput) -> DiffModel {
    let input = InternedInput::new(left.content.as_str(), right.content.as_str());
    let mut diff = Diff::compute(Algorithm::Histogram, &input);
    diff.postprocess_lines(&input);

    let left_lines = input
        .before
        .iter()
        .map(|&token| token_to_line(input.interner[token]))
        .collect::<Vec<_>>();
    let right_lines = input
        .after
        .iter()
        .map(|&token| token_to_line(input.interner[token]))
        .collect::<Vec<_>>();

    let left_len = left_lines.len();
    let right_len = right_lines.len();

    let mut rows = Vec::new();
    let mut diff_list = DiffList::new();
    let mut left_idx = 0usize;
    let mut right_idx = 0usize;

    for hunk in diff.hunks() {
        let left_start = hunk.before.start as usize;
        let left_end = hunk.before.end as usize;
        let right_start = hunk.after.start as usize;
        let right_end = hunk.after.end as usize;

        while left_idx < left_start && right_idx < right_start {
            push_row(&mut rows, DiffKind::Equal, Some(left_idx), Some(right_idx));
            left_idx += 1;
            right_idx += 1;
        }

        if left_idx < left_start {
            let block_row_begin = rows.len();
            let block_left_begin = left_idx;
            while left_idx < left_start {
                push_row(&mut rows, DiffKind::LeftOnly, Some(left_idx), None);
                left_idx += 1;
            }
            push_range(
                &mut diff_list,
                block_left_begin,
                right_idx,
                left_idx - block_left_begin,
                0,
                block_row_begin,
                rows.len() - 1,
            );
        }

        if right_idx < right_start {
            let block_row_begin = rows.len();
            let block_right_begin = right_idx;
            while right_idx < right_start {
                push_row(&mut rows, DiffKind::RightOnly, None, Some(right_idx));
                right_idx += 1;
            }
            push_range(
                &mut diff_list,
                left_idx,
                block_right_begin,
                0,
                right_idx - block_right_begin,
                block_row_begin,
                rows.len() - 1,
            );
        }

        let left_changed = left_end.saturating_sub(left_start);
        let right_changed = right_end.saturating_sub(right_start);
        let pair_count = left_changed.min(right_changed);

        let block_row_begin = rows.len();

        for _ in 0..pair_count {
            push_row(
                &mut rows,
                DiffKind::Replace,
                Some(left_idx),
                Some(right_idx),
            );
            left_idx += 1;
            right_idx += 1;
        }

        for _ in pair_count..left_changed {
            push_row(&mut rows, DiffKind::LeftOnly, Some(left_idx), None);
            left_idx += 1;
        }

        for _ in pair_count..right_changed {
            push_row(&mut rows, DiffKind::RightOnly, None, Some(right_idx));
            right_idx += 1;
        }

        if rows.len() > block_row_begin {
            push_range(
                &mut diff_list,
                left_start,
                right_start,
                left_changed,
                right_changed,
                block_row_begin,
                rows.len() - 1,
            );
        }
    }

    while left_idx < left_len && right_idx < right_len {
        push_row(&mut rows, DiffKind::Equal, Some(left_idx), Some(right_idx));
        left_idx += 1;
        right_idx += 1;
    }

    if left_idx < left_len {
        let block_row_begin = rows.len();
        let block_left_begin = left_idx;
        while left_idx < left_len {
            push_row(&mut rows, DiffKind::LeftOnly, Some(left_idx), None);
            left_idx += 1;
        }
        push_range(
            &mut diff_list,
            block_left_begin,
            right_idx,
            left_idx - block_left_begin,
            0,
            block_row_begin,
            rows.len() - 1,
        );
    }

    if right_idx < right_len {
        let block_row_begin = rows.len();
        let block_right_begin = right_idx;
        while right_idx < right_len {
            push_row(&mut rows, DiffKind::RightOnly, None, Some(right_idx));
            right_idx += 1;
        }
        push_range(
            &mut diff_list,
            left_idx,
            block_right_begin,
            0,
            right_idx - block_right_begin,
            block_row_begin,
            rows.len() - 1,
        );
    }

    diff_list.construct_significant_chain();

    DiffModel {
        line_store: LineStore {
            left: left_lines,
            right: right_lines,
        },
        rows,
        diff_list,
    }
}

#[cfg(test)]
mod tests {
    use crate::{diff_list::OpType, model::DiffKind};

    use super::{FileInput, build_diff_model};

    fn input(content: &str) -> FileInput {
        FileInput {
            content: content.to_string(),
            has_trailing_newline: content.ends_with('\n'),
        }
    }

    fn row_left_text<'a>(
        model: &'a super::DiffModel,
        row: &crate::model::DiffRow,
    ) -> Option<&'a str> {
        row.left_idx
            .and_then(|idx| model.line_store.left.get(idx))
            .map(|s| s.as_ref())
    }

    fn row_right_text<'a>(
        model: &'a super::DiffModel,
        row: &crate::model::DiffRow,
    ) -> Option<&'a str> {
        row.right_idx
            .and_then(|idx| model.line_store.right.get(idx))
            .map(|s| s.as_ref())
    }

    #[test]
    fn builds_rows_and_diff_ranges() {
        let left = input("a\nb\nc\n");
        let right = input("a\nx\nc\nd\n");

        let model = build_diff_model(&left, &right);
        assert_eq!(model.rows.len(), 4);

        assert_eq!(model.rows[0].kind, DiffKind::Equal);
        assert_eq!(model.rows[0].left_no(), Some(1));
        assert_eq!(model.rows[0].right_no(), Some(1));
        assert_eq!(row_left_text(&model, &model.rows[0]), Some("a"));
        assert_eq!(row_right_text(&model, &model.rows[0]), Some("a"));

        assert_eq!(model.rows[1].kind, DiffKind::Replace);
        assert_eq!(model.rows[1].left_no(), Some(2));
        assert_eq!(model.rows[1].right_no(), Some(2));
        assert_eq!(row_left_text(&model, &model.rows[1]), Some("b"));
        assert_eq!(row_right_text(&model, &model.rows[1]), Some("x"));

        assert_eq!(model.rows[2].kind, DiffKind::Equal);
        assert_eq!(model.rows[2].left_no(), Some(3));
        assert_eq!(model.rows[2].right_no(), Some(3));

        assert_eq!(model.rows[3].kind, DiffKind::RightOnly);
        assert_eq!(model.rows[3].left_no(), None);
        assert_eq!(model.rows[3].right_no(), Some(4));
        assert_eq!(row_right_text(&model, &model.rows[3]), Some("d"));

        assert_eq!(model.diff_list.len(), 2);
        let first = model.diff_list.get(0).expect("first range");
        assert_eq!(first.range.dbegin, 1);
        assert_eq!(first.range.dend, 1);
        assert_eq!(first.range.op, OpType::Diff);

        let second = model.diff_list.get(1).expect("second range");
        assert_eq!(second.range.dbegin, 3);
        assert_eq!(second.range.dend, 3);
        assert_eq!(second.range.op, OpType::RightOnly);
    }

    #[test]
    fn strips_crlf_line_endings_from_store() {
        let left = input("a\r\nb\r\n");
        let right = input("a\r\nc\r\n");

        let model = build_diff_model(&left, &right);
        assert_eq!(model.rows.len(), 2);
        assert_eq!(model.rows[0].kind, DiffKind::Equal);
        assert_eq!(model.rows[1].kind, DiffKind::Replace);
        assert_eq!(row_left_text(&model, &model.rows[1]), Some("b"));
        assert_eq!(row_right_text(&model, &model.rows[1]), Some("c"));

        for left_text in &model.line_store.left {
            assert!(!left_text.contains('\r'));
        }
        for right_text in &model.line_store.right {
            assert!(!right_text.contains('\r'));
        }
    }
}
