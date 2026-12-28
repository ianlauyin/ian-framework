pub mod head;
pub mod property;
pub mod selector;

use std::collections::BTreeSet;
use std::iter;

use crate::file::css::property::Property;
use crate::file::css::selector::Selector;
use crate::file::css::selector::split_selector_list;

pub struct CssFile {
    /// The selectors of all style rules at all nesting levels, in the order of the source. `.a, .b` gives two.
    pub selectors: Vec<Selector>,
    /// The names in `--name: value` and in `@property --name`.
    pub declared_properties: BTreeSet<String>,
    /// Each `var(--name)`, in the order of the source.
    pub used_properties: Vec<Property>,
}

#[derive(PartialEq, Eq)]
enum Block {
    StyleRule,
    GroupAtRule,
}

/// A style rule in one of these at-rules is nested only if the at-rule is in a style rule.
const GROUP_AT_RULES: [&str; 4] = ["media", "supports", "container", "layer"];

impl CssFile {
    pub fn parse(source: &str) -> Result<Self, String> {
        let bytes = source.as_bytes();
        let line_starts: Vec<usize> = iter::once(0).chain(source.match_indices('\n').map(|(index, _)| index + 1)).collect();
        let mut selectors = Vec::new();
        let mut declared_properties = BTreeSet::new();
        let mut used_properties = Vec::new();
        let mut open_blocks = Vec::new();
        // In an at-rule that has no style rules, such as `@keyframes` or `@font-face`.
        let mut skip_depth = 0_u32;
        let mut prelude_start = None;
        let mut index = 0;
        while let Some(&byte) = bytes.get(index) {
            match byte {
                b'/' if bytes.get(index + 1) == Some(&b'*') => {
                    let end = source.get(index + 2..).and_then(|rest| rest.find("*/")).ok_or("a comment is not closed")?;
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
                    declared_properties.extend(at_rule.and_then(|rule| Property::parse_name(rule.strip_prefix("property")?)).map(str::to_owned));
                    let group = at_rule.is_some_and(|name| GROUP_AT_RULES.iter().any(|group| name.starts_with(group)));
                    if skip_depth > 0 || (at_rule.is_some() && !group) {
                        skip_depth += 1;
                    } else if group {
                        open_blocks.push(Block::GroupAtRule);
                    } else {
                        let prelude_offset = prelude_start.unwrap_or(index);
                        let depth = open_blocks.iter().filter(|block| **block == Block::StyleRule).count();
                        for (offset, text) in split_selector_list(prelude) {
                            let (line, column) = position(source, &line_starts, prelude_offset + offset);
                            selectors.push(Selector::parse(text, line, column, depth));
                        }
                        open_blocks.push(Block::StyleRule);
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
                    let rest = source.get(index..).unwrap_or_default();
                    if prelude_start.is_none()
                        && let Some(name) = Property::parse_name(rest)
                        && rest.get(name.len()..).is_some_and(|after| after.trim_start().starts_with(':'))
                    {
                        declared_properties.insert(name.to_owned());
                    }
                    used_properties.extend(Property::parse(rest, || position(source, &line_starts, index)));
                    prelude_start.get_or_insert(index);
                }
            }
            index += 1;
        }
        if !open_blocks.is_empty() || skip_depth > 0 {
            return Err("a `{` is not closed".to_owned());
        }
        Ok(Self {
            selectors,
            declared_properties,
            used_properties,
        })
    }
}

fn position(source: &str, line_starts: &[usize], offset: usize) -> (u32, u32) {
    let line = line_starts.partition_point(|&line_start| line_start <= offset);
    let line_start = line_starts.get(line - 1).copied().unwrap_or_default();
    let column = source.get(line_start..offset).unwrap_or_default().chars().count() + 1;
    (u32::try_from(line).unwrap_or(u32::MAX), u32::try_from(column).unwrap_or(u32::MAX))
}

#[cfg(test)]
mod tests {
    use super::CssFile;

    /// `line:column`, the nesting and the head of each selector.
    fn selectors(source: &str) -> Vec<String> {
        let file = CssFile::parse(source).unwrap();
        let text = |selector: &super::Selector| format!("{}:{} {} {}", selector.line, selector.column, if selector.depth > 0 { "nested" } else { "top" }, selector.head);
        file.selectors.iter().map(text).collect()
    }

    #[test]
    fn style_rules_at_all_levels_give_selectors() {
        let source = ".a {\n    color: red;\n    .b, > .c {\n        &:hover {}\n    }\n}\n.d,\n.e {}\n";
        assert_eq!(
            selectors(source),
            [
                "1:1 top `.a`",
                "3:5 nested `.b`",
                "3:9 nested a combinator selector",
                "4:9 nested an `&` selector",
                "7:1 top `.d`",
                "8:1 top `.e`"
            ]
        );
    }

    #[test]
    fn group_at_rule_is_not_a_nesting_level_and_other_at_rules_are_skipped() {
        let source = "@media (min-width: 1px) {\n    .a {}\n}\n.b {\n    @media print {\n        .c {}\n    }\n}\n@keyframes spin {\n    from {}\n    to {}\n}\n@font-face { font-family: \"x\"; }\n";
        assert_eq!(selectors(source), ["2:5 top `.a`", "4:1 top `.b`", "6:9 nested `.c`"]);
    }

    #[test]
    fn braces_in_comments_and_strings_are_not_blocks() {
        let source = "/* .x { */\n.a { content: \"\\\"}\"; background: url('{'); }\n.é .b, .c {}\n";
        assert_eq!(selectors(source), ["2:1 top `.a`", "3:1 top `.é`", "3:8 top `.c`"]);
    }

    #[test]
    fn declared_and_used_properties_are_read_at_all_levels() {
        let source = "@property --a {\n    syntax: \"*\";\n}\n:root { --b: 1px; --c : var(--b) }\n.x--no:hover {\n    /* --no: var(--no) */\n    margin: calc(var(--a) + var( --d, var(--e)));\n    @media print { --f: 0 }\n}\n@keyframes k { to { --g: 1; top: var(--g); content: \"var(--no)\"; } }\n";
        let file = CssFile::parse(source).unwrap();
        assert!(file.declared_properties.iter().eq(["--a", "--b", "--c", "--f", "--g"]));
        let used: Vec<_> = file.used_properties.iter().map(|used| format!("{}:{} {}", used.line, used.column, used.name)).collect();
        assert_eq!(used, ["4:25 --b", "7:18 --a", "7:29 --d", "7:39 --e", "10:34 --g"]);
    }

    #[test]
    fn source_that_is_not_closed_is_an_error() {
        let error = |source: &str| CssFile::parse(source).err();
        assert_eq!(error("/* a").as_deref(), Some("a comment is not closed"));
        assert_eq!(error(".a { content: \"x }").as_deref(), Some("a string is not closed"));
        assert_eq!(error(".a {} }").as_deref(), Some("a `}` has no `{`"));
        assert_eq!(error(".a {").as_deref(), Some("a `{` is not closed"));
        assert_eq!(error("@keyframes spin { from {}").as_deref(), Some("a `{` is not closed"));
    }
}
