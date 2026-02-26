use imara_diff::{Algorithm, Diff, InternedInput, sources::words};
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState, Wrap},
};

use crate::{
    app::App,
    model::{DiffKind, DiffRow},
};

fn truncate(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }

    let char_count = text.chars().count();
    if char_count <= max_chars {
        return text.to_string();
    }

    if max_chars <= 3 {
        return ".".repeat(max_chars);
    }

    let mut out = String::with_capacity(max_chars);
    for ch in text.chars().take(max_chars - 3) {
        out.push(ch);
    }
    out.push_str("...");
    out
}

fn line_no_text(no: Option<usize>) -> String {
    no.map(|n| format!("{n:>4}"))
        .unwrap_or_else(|| "   -".to_string())
}

fn normalize_text(text: Option<&str>) -> String {
    text.unwrap_or("<none>").replace('\t', "    ")
}

fn latin_word_parts(
    left: &str,
    right: &str,
) -> (Vec<(String, bool)>, Vec<(String, bool)>) {
    let mut left_tokens = words(left)
        .map(|token| (token.to_string(), false))
        .collect::<Vec<_>>();
    let mut right_tokens = words(right)
        .map(|token| (token.to_string(), false))
        .collect::<Vec<_>>();

    if left_tokens.is_empty() && right_tokens.is_empty() {
        return (left_tokens, right_tokens);
    }

    let input = InternedInput::new(left, right);
    let mut line_diff = Diff::compute(Algorithm::Histogram, &input);
    line_diff.postprocess_lines(&input);

    let mut word_input = InternedInput::default();
    let mut word_diff = Diff::default();

    for hunk in line_diff.hunks() {
        hunk.latin_word_diff(&input, &mut word_input, &mut word_diff);

        for idx in 0..word_input.before.len() {
            if word_diff.is_removed(idx as u32) {
                if let Some((_, changed)) = left_tokens.get_mut(idx) {
                    *changed = true;
                }
            }
        }

        for idx in 0..word_input.after.len() {
            if word_diff.is_added(idx as u32) {
                if let Some((_, changed)) = right_tokens.get_mut(idx) {
                    *changed = true;
                }
            }
        }
    }

    (left_tokens, right_tokens)
}

fn prefixed_line(no: Option<usize>, mut body: Vec<Span<'static>>) -> Line<'static> {
    let mut spans = Vec::with_capacity(body.len() + 2);
    spans.push(Span::styled(
        line_no_text(no),
        Style::default()
            .fg(Color::Gray)
            .add_modifier(Modifier::BOLD),
    ));
    spans.push(Span::raw(" "));
    spans.append(&mut body);
    Line::from(spans)
}

fn build_plain_cell(
    no: Option<usize>,
    text: Option<&str>,
    width: usize,
    mut text_style: Style,
    selected: bool,
) -> Cell<'static> {
    if selected {
        text_style = text_style.add_modifier(Modifier::BOLD);
    }

    let available = width.saturating_sub(6).max(1);
    let content = truncate(&normalize_text(text), available);
    Cell::from(prefixed_line(no, vec![Span::styled(content, text_style)])).style(text_style)
}

fn build_replace_cell(
    no: Option<usize>,
    left_text: Option<&str>,
    right_text: Option<&str>,
    width: usize,
    left_side: bool,
    selected: bool,
) -> Cell<'static> {
    let available = width.saturating_sub(6).max(1);
    let left_content = truncate(&normalize_text(left_text), available);
    let right_content = truncate(&normalize_text(right_text), available);
    let (left_parts, right_parts) = latin_word_parts(&left_content, &right_content);
    let parts = if left_side { left_parts } else { right_parts };

    let base_bg = if left_side { Color::Red } else { Color::Green };

    let mut base_style = Style::default().fg(Color::Black).bg(base_bg);
    let mut diff_style = Style::default()
        .fg(Color::White)
        .bg(base_bg)
        .add_modifier(Modifier::BOLD);
    if selected {
        base_style = base_style.add_modifier(Modifier::BOLD);
        diff_style = diff_style.add_modifier(Modifier::BOLD);
    }

    let mut spans = Vec::new();
    for (token, changed) in parts {
        spans.push(Span::styled(
            token,
            if changed { diff_style } else { base_style },
        ));
    }

    if spans.is_empty() {
        spans.push(Span::styled(
            if left_side { left_content } else { right_content },
            base_style,
        ));
    }

    Cell::from(prefixed_line(no, spans)).style(base_style)
}

fn build_side_cell(
    app: &App,
    row: &DiffRow,
    left_side: bool,
    width: usize,
    selected: bool,
) -> Cell<'static> {
    let muted_style = Style::default().fg(Color::DarkGray);
    let equal_style = Style::default().fg(Color::Gray);
    let deleted_style = Style::default().fg(Color::White).bg(Color::Red);
    let added_style = Style::default().fg(Color::Black).bg(Color::Green);

    match (row.kind, left_side) {
        (DiffKind::Equal, true) => build_plain_cell(
            row.left_no(),
            app.row_left_text(row),
            width,
            equal_style,
            selected,
        ),
        (DiffKind::Equal, false) => build_plain_cell(
            row.right_no(),
            app.row_right_text(row),
            width,
            equal_style,
            selected,
        ),
        (DiffKind::Replace, true) => build_replace_cell(
            row.left_no(),
            app.row_left_text(row),
            app.row_right_text(row),
            width,
            true,
            selected,
        ),
        (DiffKind::Replace, false) => build_replace_cell(
            row.right_no(),
            app.row_left_text(row),
            app.row_right_text(row),
            width,
            false,
            selected,
        ),
        (DiffKind::LeftOnly, true) => build_plain_cell(
            row.left_no(),
            app.row_left_text(row),
            width,
            deleted_style,
            selected,
        ),
        (DiffKind::LeftOnly, false) => build_plain_cell(
            row.right_no(),
            app.row_right_text(row),
            width,
            muted_style,
            selected,
        ),
        (DiffKind::RightOnly, true) => build_plain_cell(
            row.left_no(),
            app.row_left_text(row),
            width,
            muted_style,
            selected,
        ),
        (DiffKind::RightOnly, false) => build_plain_cell(
            row.right_no(),
            app.row_right_text(row),
            width,
            added_style,
            selected,
        ),
    }
}

fn build_preview_lines(app: &App, width: usize, height: usize) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let merged = app.build_output_lines();
    if merged.is_empty() {
        lines.push(Line::from(Span::styled(
            "<empty>",
            Style::default().fg(Color::DarkGray),
        )));
        return lines;
    }

    let max_rows = height.max(1);
    let focus_idx = app
        .selected_output_anchor()
        .min(merged.len().saturating_sub(1));
    let mut start = focus_idx.saturating_sub(max_rows / 2);
    if start + max_rows > merged.len() {
        start = merged.len().saturating_sub(max_rows);
    }
    let end = (start + max_rows).min(merged.len());
    let available = width.saturating_sub(6).max(1);

    for idx in start..end {
        let is_focus = idx == focus_idx;
        let text = truncate(&normalize_text(Some(merged[idx].as_str())), available);
        let line_style = if is_focus {
            Style::default()
                .fg(Color::White)
                .bg(Color::Blue)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White).bg(Color::DarkGray)
        };
        lines.push(Line::from(vec![
            Span::styled(
                format!("{:>4}", idx + 1),
                Style::default()
                    .fg(Color::Gray)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" "),
            Span::styled(text, line_style),
        ]));
    }

    lines
}

pub fn draw(frame: &mut Frame<'_>, app: &mut App) {
    let root = frame.area();
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(6),
            Constraint::Length(8),
            Constraint::Length(3),
        ])
        .split(root);

    let title = format!(
        " {}  <->  {} ",
        app.left_path.display(),
        app.right_path.display()
    );

    let table_block = Block::default().title(title).borders(Borders::ALL);
    let table_area = table_block.inner(vertical[0]);
    frame.render_widget(table_block, vertical[0]);

    let data_rows = table_area.height.saturating_sub(2) as usize;
    app.viewport_rows = data_rows.max(1);
    app.ensure_visible(app.viewport_rows);

    let start = app.scroll.min(app.rows.len());
    let end = (start + data_rows).min(app.rows.len());

    let side_width = table_area.width.saturating_sub(9) as usize / 2;

    let rows = app.rows[start..end]
        .iter()
        .enumerate()
        .map(|(offset, row)| {
            let is_selected = start + offset == app.selected;
            let left_cell = build_side_cell(app, row, true, side_width, is_selected);
            let right_cell = build_side_cell(app, row, false, side_width, is_selected);
            let choice_style = if row.is_conflict() {
                Style::default()
                    .fg(Color::White)
                    .bg(Color::Blue)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            };
            let choice_cell = Cell::from(row.choice_label()).style(choice_style);

            Row::new(vec![left_cell, choice_cell, right_cell])
        })
        .collect::<Vec<Row>>();

    let header = Row::new(vec!["Left", "Pick", "Right"]).style(
        Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    );

    let table = Table::new(
        rows,
        [
            Constraint::Percentage(48),
            Constraint::Length(7),
            Constraint::Percentage(45),
        ],
    )
    .header(header)
    .column_spacing(1)
    .row_highlight_style(Style::default().add_modifier(Modifier::BOLD))
    .highlight_symbol(">> ");

    let mut table_state = TableState::default();
    if !app.rows.is_empty() && app.selected >= start && app.selected < end {
        table_state.select(Some(app.selected - start));
    }

    frame.render_stateful_widget(table, table_area, &mut table_state);

    let preview_block = Block::default()
        .title("Merged Preview (live)")
        .borders(Borders::ALL);
    let preview_area = preview_block.inner(vertical[1]);
    frame.render_widget(preview_block, vertical[1]);

    let preview_lines = build_preview_lines(
        app,
        preview_area.width as usize,
        preview_area.height as usize,
    );
    let preview_widget = Paragraph::new(Text::from(preview_lines)).wrap(Wrap { trim: false });
    frame.render_widget(preview_widget, preview_area);

    let pos_text = if app.rows.is_empty() {
        "0/0".to_string()
    } else {
        format!("{}/{}", app.selected + 1, app.rows.len())
    };

    let help = format!(
        "j/k or up/down move  h/l or 1/2 pick left/right  b pick both  n/p jump conflict  w write  q quit\ncolor: red=delete green=add blue=merged-preview  row: {}  conflicts: {}  output: {}  {}",
        pos_text,
        app.conflict_count(),
        app.output_path.display(),
        app.status
    );

    let footer = Paragraph::new(help)
        .block(Block::default().borders(Borders::ALL).title("Keys"))
        .wrap(Wrap { trim: true });

    frame.render_widget(footer, vertical[2]);
}

#[cfg(test)]
mod tests {
    use super::latin_word_parts;

    #[test]
    fn latin_word_parts_marks_only_changed_words() {
        let (left, right) = latin_word_parts("foo bar baz", "foo qux baz");

        assert_eq!(left.len(), 5);
        assert_eq!(right.len(), 5);

        assert_eq!(left[0].0, "foo");
        assert!(!left[0].1);
        assert_eq!(left[2].0, "bar");
        assert!(left[2].1);
        assert_eq!(left[4].0, "baz");
        assert!(!left[4].1);

        assert_eq!(right[0].0, "foo");
        assert!(!right[0].1);
        assert_eq!(right[2].0, "qux");
        assert!(right[2].1);
        assert_eq!(right[4].0, "baz");
        assert!(!right[4].1);
    }

    #[test]
    fn latin_word_parts_handles_punctuation_and_symbols() {
        let (left, right) = latin_word_parts("value += 1;", "value -= 1;");

        let left_tokens = left.iter().map(|(token, _)| token.as_str()).collect::<Vec<_>>();
        let right_tokens = right
            .iter()
            .map(|(token, _)| token.as_str())
            .collect::<Vec<_>>();
        assert!(left_tokens.contains(&"+"));
        assert!(right_tokens.contains(&"-"));

        let left_plus = left
            .iter()
            .find(|(token, _)| token == "+")
            .expect("missing '+' token");
        let right_minus = right
            .iter()
            .find(|(token, _)| token == "-")
            .expect("missing '-' token");

        assert!(left_plus.1);
        assert!(right_minus.1);
    }
}
