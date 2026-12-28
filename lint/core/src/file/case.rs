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
    /// `draw_item`.
    Snake,
}

impl Case {
    pub fn matches(self, name: &str) -> bool {
        let Some(first) = name.chars().next() else { return false };
        let is_alphanumeric = name.chars().all(|c| c.is_ascii_alphanumeric());
        match self {
            Self::AllUpper => {
                let is_upper_words = name.split('_').all(|word| !word.is_empty() && word.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()));
                first.is_ascii_uppercase() && is_upper_words
            }
            Self::Pascal => first.is_ascii_uppercase() && is_alphanumeric,
            Self::Camel => first.is_ascii_lowercase() && is_alphanumeric,
            Self::Kebab | Self::Snake => name == self.convert(name),
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::AllUpper => "`ALL_UPPER`",
            Self::Pascal => "`PascalCase`",
            Self::Camel => "`camelCase`",
            Self::Kebab => "`kebab-case`",
            Self::Snake => "`snake_case`",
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
            Self::AllUpper => lower_words.join("_").to_ascii_uppercase(),
            Self::Kebab => lower_words.join("-"),
            Self::Snake => lower_words.join("_"),
            Self::Pascal | Self::Camel => {
                let mut out = String::new();
                for (index, word) in lower_words.iter().enumerate() {
                    let stays_lower = index == 0 && self == Self::Camel;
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

#[cfg(test)]
mod tests {
    use super::Case;

    #[test]
    fn name_matches_its_case() {
        let matching = |case: Case, names: &[&str]| names.iter().map(|name| case.matches(name)).collect::<Vec<_>>();
        assert_eq!(
            matching(Case::AllUpper, &["DRAW_ITEM", "MAX", "A1", "Draw_Item", "DRAW__ITEM", "_A", "1A", ""]),
            [true, true, true, false, false, false, false, false]
        );
        assert_eq!(matching(Case::Pascal, &["DrawItem", "A", "drawItem", "Draw_Item", ""]), [true, true, false, false, false]);
        assert_eq!(matching(Case::Camel, &["drawItem", "a1", "DrawItem", "draw-item", ""]), [true, true, false, false, false]);
        assert_eq!(matching(Case::Kebab, &["draw-item", "item2", "drawItem", "draw_item", ""]), [true, true, false, false, false]);
        assert_eq!(matching(Case::Snake, &["draw_item", "item2", "drawItem", "draw-item", ""]), [true, true, false, false, false]);
    }

    #[test]
    fn name_converts_to_each_case() {
        let convert = |name: &str| [Case::AllUpper, Case::Pascal, Case::Camel, Case::Kebab].map(|case| case.convert(name));
        assert_eq!(convert("drawItem"), ["DRAW_ITEM", "DrawItem", "drawItem", "draw-item"]);
        assert_eq!(convert("DRAW_ITEM"), ["DRAW_ITEM", "DrawItem", "drawItem", "draw-item"]);
        assert_eq!(convert("draw-item.util"), ["DRAW_ITEM_UTIL", "DrawItemUtil", "drawItemUtil", "draw-item-util"]);
        assert_eq!(convert("$store"), ["STORE", "Store", "store", "store"]);
        assert_eq!(
            ["drawItem", "DRAW_ITEM", "draw-item.util", "HTTPServer"].map(|name| Case::Snake.convert(name)),
            ["draw_item", "draw_item", "draw_item_util", "http_server"]
        );
    }

    #[test]
    fn acronym_and_digit_are_word_borders() {
        assert_eq!(Case::Kebab.convert("HTTPServer"), "http-server");
        assert_eq!(Case::Pascal.convert("HTTPServer"), "HttpServer");
        assert_eq!(Case::AllUpper.convert("item2Name"), "ITEM2_NAME");
    }
}
