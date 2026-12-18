use crate::file::css::head::SelectorHead;

pub struct Selector {
    pub line: u32,
    pub column: u32,
    /// In a style rule. A selector in a top-level `@media` block is not nested.
    pub nested: bool,
    /// The first simple selector.
    pub head: SelectorHead,
    /// The selector is only `head`. `.root` gives `true`, `.root > .a` and `.root.on` give `false`.
    pub head_only: bool,
}

impl Selector {
    pub fn parse(text: &str, line: u32, column: u32, nested: bool) -> Self {
        let (head, head_only) = SelectorHead::parse(text);
        Self {
            line,
            column,
            nested,
            head,
            head_only,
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
