use std::iter;

/// The text of a file and the offset of the start of each line.
pub(super) struct Source<'a> {
    pub(super) text: &'a str,
    line_starts: Vec<u32>,
}

impl<'a> Source<'a> {
    pub(super) fn new(text: &'a str) -> Self {
        let line_starts = iter::once(0)
            .chain(text.match_indices('\n').map(|(index, _)| index as u32 + 1))
            .collect();
        Self { text, line_starts }
    }

    /// The line and the column of `offset`, from 1. The column counts characters.
    pub(super) fn position(&self, offset: u32) -> (u32, u32) {
        let line = self.line_starts.partition_point(|start| *start <= offset);
        let start = self
            .line_starts
            .get(line.saturating_sub(1))
            .copied()
            .unwrap_or_default();
        let column = self
            .text
            .get(start as usize..offset as usize)
            .map_or(0, |text| text.chars().count());
        (line as u32, column as u32 + 1)
    }
}
