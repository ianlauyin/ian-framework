//! The case of a name.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NameCase {
    /// `DRAW_ITEM`.
    UpperSnake,
    /// `DrawItem`.
    PascalCase,
    /// `drawItem`.
    LowerCamel,
    /// `draw-item`.
    KebabCase,
}

impl NameCase {
    pub fn matches(self, name: &str) -> bool {
        let Some(first) = name.chars().next() else { return false };
        let is_alphanumeric = name.chars().all(|c| c.is_ascii_alphanumeric());
        match self {
            Self::UpperSnake => {
                let is_upper_words = name.split('_').all(|word| !word.is_empty() && word.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()));
                first.is_ascii_uppercase() && is_upper_words
            }
            Self::PascalCase => first.is_ascii_uppercase() && is_alphanumeric,
            Self::LowerCamel => first.is_ascii_lowercase() && is_alphanumeric,
            Self::KebabCase => name == self.convert(name),
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::UpperSnake => "`ALL_UPPER`",
            Self::PascalCase => "`PascalCase`",
            Self::LowerCamel => "`camelCase`",
            Self::KebabCase => "`kebab-case`",
        }
    }

    pub fn convert(self, name: &str) -> String {
        let chars: Vec<char> = name.chars().collect();
        let mut lower_words: Vec<String> = Vec::new();
        let mut previous: Option<char> = None;
        for (index, &c) in chars.iter().enumerate() {
            if matches!(c, '_' | '-' | '$' | '.') {
                previous = None;
                continue;
            }
            let starts_word = previous.is_none_or(|previous| {
                let after_lower_or_digit = previous.is_ascii_lowercase() || previous.is_ascii_digit();
                let after_acronym = previous.is_ascii_uppercase() && chars.get(index + 1).is_some_and(char::is_ascii_lowercase);
                c.is_ascii_uppercase() && (after_lower_or_digit || after_acronym)
            });
            if starts_word {
                lower_words.push(String::new());
            }
            if let Some(word) = lower_words.last_mut() {
                word.push(c.to_ascii_lowercase());
            }
            previous = Some(c);
        }

        match self {
            Self::UpperSnake => lower_words.join("_").to_ascii_uppercase(),
            Self::KebabCase => lower_words.join("-"),
            Self::PascalCase | Self::LowerCamel => {
                let mut out = String::new();
                for (index, word) in lower_words.iter().enumerate() {
                    let stays_lower = index == 0 && self == Self::LowerCamel;
                    let mut rest = word.chars();
                    if let Some(first) = rest.next() {
                        out.push(if stays_lower { first } else { first.to_ascii_uppercase() });
                        out.push_str(rest.as_str());
                    }
                }
                out
            }
        }
    }
}
