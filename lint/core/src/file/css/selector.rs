use crate::file::css::head::Head;

#[derive(PartialEq, Eq)]
pub struct Selector {
    pub line: u32,
    pub column: u32,
    /// The number of style rules that it is in: 0 at the top level. A top-level `@media` block is not a level.
    pub depth: usize,
    /// The first simple selector.
    pub head: Head,
}

impl Selector {
    pub fn parse(text: &str, line: u32, column: u32, depth: usize) -> Self {
        Self {
            line,
            column,
            depth,
            head: Head::parse(text),
        }
    }
}

pub fn split_selector_list(prelude: &str) -> Vec<(usize, &str)> {
    let mut parts = Vec::new();
    let mut depth = 0_i32;
    let mut start = 0;
    for (index, c) in prelude.char_indices() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(trim_with_offset(prelude, start, index));
                start = index + 1;
            }
            _ => {}
        }
    }
    parts.push(trim_with_offset(prelude, start, prelude.len()));
    parts
}

fn trim_with_offset(prelude: &str, start: usize, end: usize) -> (usize, &str) {
    let part = prelude.get(start..end).unwrap_or_default();
    let leading_whitespace = part.len() - part.trim_start().len();
    (start + leading_whitespace, part.trim())
}

#[cfg(test)]
mod tests {
    use super::split_selector_list;

    #[test]
    fn selector_list_splits_at_the_commas_that_are_not_in_brackets() {
        assert_eq!(split_selector_list(".a"), [(0, ".a")]);
        assert_eq!(split_selector_list(".a, .b:is(.c, .d),\n  [data-x=a,b]"), [(0, ".a"), (4, ".b:is(.c, .d)"), (21, "[data-x=a,b]")]);
    }
}
