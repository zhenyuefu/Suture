use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffKind {
    Equal,
    Replace,
    LeftOnly,
    RightOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergeChoice {
    Left,
    Right,
    Both,
}

#[derive(Clone, Debug)]
pub struct DiffRow {
    pub left_idx: Option<usize>,
    pub right_idx: Option<usize>,
    pub kind: DiffKind,
    pub choice: MergeChoice,
}

impl DiffRow {
    pub fn is_conflict(&self) -> bool {
        !matches!(self.kind, DiffKind::Equal)
    }

    pub fn choose_left(&mut self) {
        self.choice = MergeChoice::Left;
    }

    pub fn choose_right(&mut self) {
        self.choice = MergeChoice::Right;
    }

    pub fn choose_both(&mut self) {
        self.choice = MergeChoice::Both;
    }

    pub fn choice_label(&self) -> &'static str {
        match self.kind {
            DiffKind::Equal => " = ",
            DiffKind::Replace => match self.choice {
                MergeChoice::Left => " L ",
                MergeChoice::Right => " R ",
                MergeChoice::Both => " B ",
            },
            DiffKind::LeftOnly => match self.choice {
                MergeChoice::Right => " - ",
                MergeChoice::Left | MergeChoice::Both => " L ",
            },
            DiffKind::RightOnly => match self.choice {
                MergeChoice::Left => " - ",
                MergeChoice::Right | MergeChoice::Both => " R ",
            },
        }
    }

    pub fn left_no(&self) -> Option<usize> {
        self.left_idx.map(|idx| idx + 1)
    }

    pub fn right_no(&self) -> Option<usize> {
        self.right_idx.map(|idx| idx + 1)
    }
}

#[derive(Clone, Debug, Default)]
pub struct LineStore {
    pub left: Vec<Arc<str>>,
    pub right: Vec<Arc<str>>,
}

#[derive(Debug)]
pub enum AppExit {
    Saved(PathBuf),
    Quit,
}

#[derive(Debug)]
pub enum AppAction {
    Continue,
    Exit(AppExit),
}
