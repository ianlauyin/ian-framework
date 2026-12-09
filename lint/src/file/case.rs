//! The case of a name.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Case {
    /// `DRAW_ITEM`.
    AllUpper,
    /// `DrawItem`.
    Pascal,
    /// `drawItem`.
    Camel,
    /// `draw-item`.
    Kebab,
}

impl Case {
    pub fn matches(self, name: &str) -> bool {
        let Some(first) = name.chars().next() else {
            return false;
        };
        let is_alphanumeric = name.chars().all(|c| c.is_ascii_alphanumeric());
        match self {
            Self::AllUpper => {
                let is_upper_words = name.split('_').all(|word| {
                    !word.is_empty()
                        && word
                            .chars()
                            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
                });
                first.is_ascii_uppercase() && is_upper_words
            }
            Self::Pascal => first.is_ascii_uppercase() && is_alphanumeric,
            Self::Camel => first.is_ascii_lowercase() && is_alphanumeric,
            Self::Kebab => name == self.convert(name),
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::AllUpper => "`ALL_UPPER`",
            Self::Pascal => "`PascalCase`",
            Self::Camel => "`camelCase`",
            Self::Kebab => "`kebab-case`",
        }
    }

    /// The words of `name` in this case: `drawItem` gives `DRAW_ITEM`, `DrawItem`, `drawItem` or `draw-item`.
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
                let after_lower_or_digit =
                    previous.is_ascii_lowercase() || previous.is_ascii_digit();
                let after_acronym = previous.is_ascii_uppercase()
                    && chars.get(index + 1).is_some_and(char::is_ascii_lowercase);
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
            Self::AllUpper => lower_words.join("_").to_ascii_uppercase(),
            Self::Kebab => lower_words.join("-"),
            Self::Pascal | Self::Camel => {
                let mut out = String::new();
                for (index, word) in lower_words.iter().enumerate() {
                    let stays_lower = index == 0 && self == Self::Camel;
                    let mut rest = word.chars();
                    if let Some(first) = rest.next() {
                        out.push(if stays_lower {
                            first
                        } else {
                            first.to_ascii_uppercase()
                        });
                        out.push_str(rest.as_str());
                    }
                }
                out
            }
        }
    }
}
