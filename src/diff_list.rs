#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpType {
    None,
    LeftOnly,
    RightOnly,
    Diff,
    Trivial,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffRange {
    pub begin: [usize; 2],
    pub len: [usize; 2],
    pub dbegin: usize,
    pub dend: usize,
    pub op: OpType,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffRangeInfo {
    pub range: DiffRange,
    pub next: Option<usize>,
    pub prev: Option<usize>,
}

impl DiffRangeInfo {
    pub fn new(range: DiffRange) -> Self {
        Self {
            range,
            next: None,
            prev: None,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DiffList {
    diffs: Vec<DiffRangeInfo>,
    first_significant: Option<usize>,
    last_significant: Option<usize>,
}

#[allow(dead_code)]
impl DiffList {
    pub fn new() -> Self {
        Self {
            diffs: Vec::with_capacity(64),
            first_significant: None,
            last_significant: None,
        }
    }

    pub fn len(&self) -> usize {
        self.diffs.len()
    }

    pub fn push(&mut self, range: DiffRange) -> usize {
        self.diffs.push(DiffRangeInfo::new(range));
        self.diffs.len() - 1
    }

    pub fn get(&self, idx: usize) -> Option<&DiffRangeInfo> {
        self.diffs.get(idx)
    }

    pub fn first_significant(&self) -> Option<usize> {
        self.first_significant
    }

    pub fn last_significant(&self) -> Option<usize> {
        self.last_significant
    }

    pub fn next_significant(&self, idx: usize) -> Option<usize> {
        self.get(idx).and_then(|d| d.next)
    }

    pub fn prev_significant(&self, idx: usize) -> Option<usize> {
        self.get(idx).and_then(|d| d.prev)
    }

    pub fn significant_count(&self) -> usize {
        self.diffs
            .iter()
            .filter(|d| !matches!(d.range.op, OpType::Trivial | OpType::None))
            .count()
    }

    pub fn construct_significant_chain(&mut self) {
        self.first_significant = None;
        self.last_significant = None;
        let mut prev: Option<usize> = None;

        for i in 0..self.diffs.len() {
            self.diffs[i].next = None;
            self.diffs[i].prev = None;

            if matches!(self.diffs[i].range.op, OpType::Trivial | OpType::None) {
                continue;
            }

            self.diffs[i].prev = prev;
            if let Some(prev_idx) = prev {
                self.diffs[prev_idx].next = Some(i);
            }
            prev = Some(i);

            if self.first_significant.is_none() {
                self.first_significant = Some(i);
            }
            self.last_significant = Some(i);
        }
    }

    pub fn line_rel_diff(&self, line: usize, idx: usize) -> Option<i8> {
        let diff = self.get(idx)?;
        if line < diff.range.dbegin {
            Some(-1)
        } else if line > diff.range.dend {
            Some(1)
        } else {
            Some(0)
        }
    }

    pub fn line_to_diff(&self, line: usize) -> Option<usize> {
        if self.diffs.is_empty() {
            return None;
        }

        let first = self.diffs.first()?;
        let last = self.diffs.last()?;
        if line < first.range.dbegin || line > last.range.dend {
            return None;
        }

        let mut left = 0usize;
        let mut right = self.diffs.len() - 1;
        while left <= right {
            let mid = (left + right) / 2;
            match self.line_rel_diff(line, mid)? {
                -1 => {
                    if mid == 0 {
                        break;
                    }
                    right = mid - 1;
                }
                0 => return Some(mid),
                1 => {
                    left = mid + 1;
                }
                _ => unreachable!(),
            }
        }

        None
    }

    pub fn next_significant_from_line(&self, line: usize) -> Option<usize> {
        self.diffs
            .iter()
            .enumerate()
            .find(|(_, d)| {
                !matches!(d.range.op, OpType::Trivial | OpType::None) && d.range.dbegin > line
            })
            .map(|(idx, _)| idx)
    }

    pub fn prev_significant_from_line(&self, line: usize) -> Option<usize> {
        self.diffs
            .iter()
            .enumerate()
            .rev()
            .find(|(_, d)| {
                !matches!(d.range.op, OpType::Trivial | OpType::None) && d.range.dend < line
            })
            .map(|(idx, _)| idx)
    }
}

#[cfg(test)]
mod tests {
    use super::{DiffList, DiffRange, OpType};

    fn diff(dbegin: usize, dend: usize, op: OpType) -> DiffRange {
        DiffRange {
            begin: [0, 0],
            len: [0, 0],
            dbegin,
            dend,
            op,
        }
    }

    #[test]
    fn significant_chain_links_only_non_trivial_ranges() {
        let mut list = DiffList::new();
        list.push(diff(0, 0, OpType::None));
        list.push(diff(2, 3, OpType::Diff));
        list.push(diff(5, 6, OpType::LeftOnly));
        list.push(diff(8, 8, OpType::Trivial));
        list.construct_significant_chain();

        assert_eq!(list.first_significant(), Some(1));
        assert_eq!(list.next_significant(1), Some(2));
        assert_eq!(list.prev_significant(2), Some(1));
        assert_eq!(list.last_significant(), Some(2));
        assert_eq!(list.significant_count(), 2);
    }

    #[test]
    fn line_to_diff_uses_binary_search_ranges() {
        let mut list = DiffList::new();
        list.push(diff(1, 2, OpType::Diff));
        list.push(diff(5, 5, OpType::RightOnly));
        list.push(diff(8, 10, OpType::LeftOnly));
        list.construct_significant_chain();

        assert_eq!(list.line_to_diff(0), None);
        assert_eq!(list.line_to_diff(1), Some(0));
        assert_eq!(list.line_to_diff(5), Some(1));
        assert_eq!(list.line_to_diff(9), Some(2));
        assert_eq!(list.line_to_diff(11), None);
    }
}
