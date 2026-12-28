use std::iter;

pub struct Comment {
    /// The text without `//` or `/*` and `*/`.
    pub text: String,
    pub line: u32,
    pub column: u32,
    pub is_line: bool,
    /// `///`, `//!`, `/**`, or `/*!`.
    pub is_doc: bool,
}

/// The comments of a file that `syn` can parse, in the order of the source. `syn` does not keep a comment, so this
/// reads the text: it skips each string, each raw string, and each character literal.
pub(super) fn comments(source: &str) -> Vec<Comment> {
    let bytes = source.as_bytes();
    let line_starts: Vec<usize> = iter::once(0).chain(source.match_indices('\n').map(|(index, _)| index + 1)).collect();
    let mut found = Vec::new();
    let mut index = 0;
    while let Some(&byte) = bytes.get(index) {
        let next = bytes.get(index + 1).copied();
        match byte {
            b'/' if next == Some(b'/') => {
                let end = source.get(index..).and_then(|rest| rest.find('\n')).map_or(bytes.len(), |length| index + length);
                found.push(comment(source, &line_starts, index, index + 2, end, true));
                index = end;
            }
            b'/' if next == Some(b'*') => {
                let end = block_end(bytes, index + 2);
                found.push(comment(source, &line_starts, index, index + 2, end.saturating_sub(2), false));
                index = end;
            }
            b'"' => index = string_end(bytes, index + 1),
            b'r' | b'b' if !bytes.get(index.wrapping_sub(1)).is_some_and(|&before| is_name_byte(before)) => {
                index = raw_string_end(bytes, index).unwrap_or(index + 1);
            }
            b'\'' => index = quote_end(source, index),
            _ => index += 1,
        }
    }
    found
}

fn comment(source: &str, line_starts: &[usize], start: usize, text_start: usize, text_end: usize, is_line: bool) -> Comment {
    let text = source.get(text_start..text_end).unwrap_or_default();
    let line = line_starts.partition_point(|&line_start| line_start <= start);
    let line_start = line_starts.get(line.saturating_sub(1)).copied().unwrap_or_default();
    let column = source.get(line_start..start).unwrap_or_default().chars().count() + 1;
    let doc_mark = if is_line { '/' } else { '*' };
    Comment {
        text: text.to_owned(),
        line: line as u32,
        column: column as u32,
        is_line,
        is_doc: text.starts_with('!') || (text.starts_with(doc_mark) && !text.get(1..).is_some_and(|rest| rest.starts_with(doc_mark))),
    }
}

/// The index after the `*/` that closes the block comment whose text starts at `index`. A block comment can contain
/// a block comment.
fn block_end(bytes: &[u8], mut index: usize) -> usize {
    let mut depth = 1_u32;
    while let Some(&byte) = bytes.get(index) {
        let next = bytes.get(index + 1).copied();
        if byte == b'/' && next == Some(b'*') {
            depth += 1;
            index += 2;
        } else if byte == b'*' && next == Some(b'/') {
            depth -= 1;
            index += 2;
            if depth == 0 {
                break;
            }
        } else {
            index += 1;
        }
    }
    index
}

/// The index after the `"` that closes the string whose text starts at `index`.
fn string_end(bytes: &[u8], mut index: usize) -> usize {
    while let Some(&byte) = bytes.get(index) {
        index += if byte == b'\\' { 2 } else { 1 };
        if byte == b'"' {
            break;
        }
    }
    index
}

/// The index after a raw string that starts at `index` with `r` or `br`. `None` when no raw string starts there.
fn raw_string_end(bytes: &[u8], index: usize) -> Option<usize> {
    let after_b = if bytes.get(index) == Some(&b'b') { index + 1 } else { index };
    if bytes.get(after_b) != Some(&b'r') {
        return None;
    }
    let hashes = bytes.get(after_b + 1..)?.iter().take_while(|&&byte| byte == b'#').count();
    let mut at = after_b + 1 + hashes;
    if bytes.get(at) != Some(&b'"') {
        return None;
    }
    at += 1;
    while let Some(&byte) = bytes.get(at) {
        at += 1;
        if byte == b'"' && bytes.get(at..at + hashes).is_some_and(|close| close.iter().all(|&hash| hash == b'#')) {
            return Some(at + hashes);
        }
    }
    Some(at)
}

/// The index after the character literal that starts at `index`, or after the `'` of a lifetime.
fn quote_end(source: &str, index: usize) -> usize {
    let rest = source.get(index + 1..).unwrap_or_default();
    let mut chars = rest.chars();
    let Some(first) = chars.next() else {
        return index + 1;
    };
    if first == '\\' {
        let escaped = chars.next().map_or(0, char::len_utf8);
        let close = rest.get(1 + escaped..).and_then(|after| after.find('\'')).map_or(0, |length| length + 1);
        return index + 2 + escaped + close;
    }
    if chars.next() == Some('\'') { index + first.len_utf8() + 2 } else { index + 1 }
}

const fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

#[cfg(test)]
mod tests {
    use super::comments;

    /// `line:column` and the text of each comment.
    fn found(source: &str) -> Vec<String> {
        comments(source).iter().map(|comment| format!("{}:{}{}", comment.line, comment.column, comment.text)).collect()
    }

    #[test]
    fn a_line_comment_and_a_block_comment_have_a_text_and_a_position() {
        assert_eq!(found("// a\nlet é = 1; // b\n/* c\n/* d */ */ fn e() {} /* f"), ["1:1 a", "2:12 b", "3:1 c\n/* d */ ", "4:22"]);
    }

    #[test]
    fn the_text_of_a_string_and_a_character_is_not_a_comment() {
        let source = "\
let a = \"// \\\" // \";
let b = r#\"// \" // \"#;
let c = br\"//\";
let d = ['\"', '\\'', '\\u{2f}', 'é']; // end
fn e<'a>(a: &'a str) {} // lifetime
let f = bar\"\"; // name
";
        assert_eq!(found(source), ["4:37 end", "5:25 lifetime", "6:16 name"]);
    }

    #[test]
    fn a_doc_comment_has_a_doc_mark() {
        let source = "/// a\n//! b\n/** c */\n/*! d */\n// e\n//// f\n/* g */\n/*** h */\n";
        let kinds: Vec<_> = comments(source).iter().map(|comment| (comment.is_line, comment.is_doc)).collect();
        assert_eq!(
            kinds,
            [(true, true), (true, true), (false, true), (false, true), (true, false), (true, false), (false, false), (false, false)]
        );
    }
}
