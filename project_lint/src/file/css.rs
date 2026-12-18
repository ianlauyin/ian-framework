pub mod comment;
pub mod head;
pub mod selector;

use std::iter;

use crate::file::css::comment::Comment;
use crate::file::css::selector::{Selector, split_selector_list};

pub struct CssFile {
    pub comments: Vec<Comment>,
    /// The selectors of all style rules at all nesting levels, in the order of the source. `.a, .b` gives two.
    pub selectors: Vec<Selector>,
}

#[derive(PartialEq, Eq)]
enum CssBlockKind {
    StyleRule,
    GroupAtRule,
}

/// A style rule in one of these at-rules is nested only if the at-rule is in a style rule.
const GROUP_AT_RULES: [&str; 4] = ["media", "supports", "container", "layer"];

impl CssFile {
    pub fn parse(source: &str) -> Result<Self, String> {
        let bytes = source.as_bytes();
        let line_starts: Vec<usize> = iter::once(0).chain(source.match_indices('\n').map(|(index, _)| index + 1)).collect();
        let mut comments = Vec::new();
        let mut selectors = Vec::new();
        let mut open_blocks = Vec::new();
        // In an at-rule that has no style rules, such as `@keyframes` or `@font-face`.
        let mut skip_depth = 0_u32;
        let mut prelude_start = None;
        let mut index = 0;
        while let Some(&byte) = bytes.get(index) {
            match byte {
                b'/' if bytes.get(index + 1) == Some(&b'*') => {
                    let end = source.get(index + 2..).and_then(|rest| rest.find("*/")).ok_or("a comment is not closed")?;
                    let (line, column) = position(source, &line_starts, index);
                    let text = source.get(index + 2..index + 2 + end).unwrap_or_default().to_owned();
                    comments.push(Comment { text, line, column });
                    index += 2 + end + 2;
                    continue;
                }
                b'"' | b'\'' => {
                    prelude_start.get_or_insert(index);
                    index += 1;
                    loop {
                        match *bytes.get(index).ok_or("a string is not closed")? {
                            b'\\' => index += 2,
                            next if next == byte => break,
                            _ => index += 1,
                        }
                    }
                }
                b'{' => {
                    let prelude = prelude_start.and_then(|start| source.get(start..index)).unwrap_or_default().trim();
                    let at_rule = prelude.strip_prefix('@');
                    let group = at_rule.is_some_and(|name| GROUP_AT_RULES.iter().any(|group| name.starts_with(group)));
                    if skip_depth > 0 || (at_rule.is_some() && !group) {
                        skip_depth += 1;
                    } else if group {
                        open_blocks.push(CssBlockKind::GroupAtRule);
                    } else {
                        let prelude_offset = prelude_start.unwrap_or(index);
                        let nested = open_blocks.contains(&CssBlockKind::StyleRule);
                        for (offset, text) in split_selector_list(prelude) {
                            let (line, column) = position(source, &line_starts, prelude_offset + offset);
                            selectors.push(Selector::parse(text, line, column, nested));
                        }
                        open_blocks.push(CssBlockKind::StyleRule);
                    }
                    prelude_start = None;
                }
                b'}' => {
                    if skip_depth > 0 {
                        skip_depth -= 1;
                    } else {
                        open_blocks.pop().ok_or("a `}` has no `{`")?;
                    }
                    prelude_start = None;
                }
                b';' => prelude_start = None,
                _ if byte.is_ascii_whitespace() => {}
                _ => {
                    prelude_start.get_or_insert(index);
                }
            }
            index += 1;
        }
        if !open_blocks.is_empty() || skip_depth > 0 {
            return Err("a `{` is not closed".to_owned());
        }
        Ok(Self { comments, selectors })
    }
}

fn position(source: &str, line_starts: &[usize], offset: usize) -> (u32, u32) {
    let line = line_starts.partition_point(|&line_start| line_start <= offset);
    let line_start = line_starts.get(line - 1).copied().unwrap_or_default();
    let column = source.get(line_start..offset).unwrap_or_default().chars().count() + 1;
    (u32::try_from(line).unwrap_or(u32::MAX), u32::try_from(column).unwrap_or(u32::MAX))
}
