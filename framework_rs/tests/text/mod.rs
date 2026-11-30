use ian_framework_rs::text::non_blank;

#[test]
fn a_blank_text_gives_none() {
    assert_eq!(non_blank(""), None);
    assert_eq!(non_blank("   "), None);
    assert_eq!(non_blank(" Team A "), Some("Team A"));
}
