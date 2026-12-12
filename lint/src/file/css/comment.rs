pub struct Comment {
    /// The text without `/*` and `*/`.
    pub text: String,
    pub line: u32,
    pub column: u32,
}
