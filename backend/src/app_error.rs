use std::error::Error;
use std::fmt;
use std::iter;

#[macro_export]
macro_rules! app_error {
    ($(severity = $severity:expr,)? code = $code:expr, $message:expr $(, source = $source:expr)? $(,)?) => {{
        let app_error = $crate::app_error::AppError::__new(
            $crate::app_error::ErrorSeverity::Error,
            $code,
            $message,
            file!(),
            line!(),
        );
        $( let app_error = app_error.with_severity($severity); )?
        $( let app_error = app_error.__with_source($source); )?
        app_error
    }};
}

#[derive(Debug, PartialEq, Eq)]
pub enum ErrorSeverity {
    Warn,
    Error,
}

impl ErrorSeverity {
    pub const fn as_str(&self) -> &'static str {
        match self {
            ErrorSeverity::Warn => "WARN",
            ErrorSeverity::Error => "ERROR",
        }
    }
}

pub struct AppError {
    severity: ErrorSeverity,
    code: &'static str,
    message: String,
    location: ErrorSite,
    source: Option<Box<dyn Error + Send + Sync>>,
}

impl AppError {
    #[doc(hidden)]
    pub fn __new(
        severity: ErrorSeverity,
        code: &'static str,
        message: impl Into<String>,
        file: &'static str,
        line: u32,
    ) -> Self {
        Self {
            severity,
            code,
            message: message.into(),
            location: ErrorSite { file, line },
            source: None,
        }
    }

    #[doc(hidden)]
    pub fn __with_source<E>(self, source: E) -> Self
    where
        E: Error + Send + Sync + 'static,
    {
        Self {
            source: Some(Box::new(source)),
            ..self
        }
    }

    pub const fn severity(&self) -> &ErrorSeverity {
        &self.severity
    }

    pub const fn code(&self) -> &'static str {
        self.code
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub const fn location(&self) -> (&'static str, u32) {
        (self.location.file, self.location.line)
    }

    pub fn source_app_error(&self) -> Option<&AppError> {
        self.source.as_deref()?.downcast_ref::<AppError>()
    }

    pub fn with_severity(self, severity: ErrorSeverity) -> Self {
        Self { severity, ..self }
    }

    pub fn with_code(self, code: &'static str) -> Self {
        Self { code, ..self }
    }

    pub fn app_error_chain(&self) -> impl Iterator<Item = &AppError> {
        iter::successors(Some(self), |app_error| app_error.source_app_error())
    }
}

impl fmt::Debug for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppError")
            .field("severity", &self.severity)
            .field("code", &self.code)
            .field("message", &self.message)
            .field("location", &self.location())
            .finish_non_exhaustive()
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.source
            .as_deref()
            .map(|source| source as &(dyn Error + 'static))
    }
}

impl From<&AppError> for String {
    fn from(app_error: &AppError) -> Self {
        let mut lines = Vec::new();
        for (index, node) in app_error.app_error_chain().enumerate() {
            lines.push(format!(
                "{index}: {} [{}] {} at {}:{}",
                node.severity.as_str(),
                node.code,
                node.message,
                node.location.file,
                node.location.line
            ));
        }
        lines.join("\n")
    }
}

impl From<AppError> for String {
    fn from(app_error: AppError) -> Self {
        Self::from(&app_error)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ErrorSite {
    file: &'static str,
    line: u32,
}

#[cfg(test)]
mod test {
    use super::*;
    use std::io;

    #[test]
    fn exception_records_the_file_and_the_line_of_the_call() {
        let error = app_error!(code = "ENV_MISSING", "APP_KEY is required");
        let line = line!() - 1;
        assert_eq!(error.location(), (file!(), line));
        let external = app_error!(
            code = "ENV_SECRET",
            "x",
            source = io::Error::other("refused"),
        );
        assert!(external.source_app_error().is_none());
        assert!(
            Error::source(&external)
                .unwrap()
                .downcast_ref::<io::Error>()
                .is_some()
        );
    }

    #[test]
    fn trace_follows_each_exception_source() {
        let root = app_error!(code = "ENV_INVALID", "port is not a number");
        let middle = app_error!(code = "ENV_SECRET", "cannot read the secret", source = root);
        let top = app_error!(code = "ENV_MISSING", "app cannot start", source = middle);
        let causes: Vec<_> = top.app_error_chain().map(|e| e.code()).collect();
        assert_eq!(causes, ["ENV_MISSING", "ENV_SECRET", "ENV_INVALID"]);
    }

    #[test]
    fn with_source_stores_the_external_error() {
        let error = app_error!(
            code = "ENV_SECRET",
            "cannot connect",
            source = io::Error::new(io::ErrorKind::ConnectionRefused, "refused"),
        );
        assert!(error.source_app_error().is_none());
        let causes: Vec<_> = error
            .app_error_chain()
            .map(|e| (e.code(), e.message()))
            .collect();
        assert_eq!(causes, [("ENV_SECRET", "cannot connect")]);
        let io_error = Error::source(&error)
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap();
        assert_eq!(io_error.kind(), io::ErrorKind::ConnectionRefused);
        assert!(!error.to_string().contains("refused"));
        assert!(!String::from(&error).contains("refused"));
    }

    #[test]
    fn with_code_keeps_the_message_and_source() {
        let error = app_error!(
            code = "ENV_MISSING",
            "outer",
            source = app_error!(code = "ENV_INVALID", "bad"),
        );
        let error = error.with_code("ENV_SECRET");
        assert_eq!(error.code(), "ENV_SECRET");
        assert_eq!(error.message(), "outer");
        let cause = error.source_app_error().unwrap();
        assert_eq!(cause.code(), "ENV_INVALID");
        assert_eq!(cause.message(), "bad");
    }

    #[test]
    fn an_exception_given_as_source_keeps_its_code() {
        let inner = app_error!(code = "ENV_INVALID", "inner");
        let location = inner.location();
        let outer = app_error!(code = "ENV_SECRET", "outer", source = inner);
        let cause = outer.source_app_error().unwrap();
        assert_eq!(cause.code(), "ENV_INVALID");
        assert_eq!(cause.location(), location);
    }

    #[test]
    fn a_warn_exception_shows_its_severity_and_code() {
        let warn = app_error!(severity = ErrorSeverity::Warn, code = "SLOW", "slow",);
        assert_eq!(warn.code(), "SLOW");
        assert_eq!(warn.severity(), &ErrorSeverity::Warn);
        assert!(String::from(&warn).starts_with("0: WARN [SLOW] slow at "));
    }

    #[test]
    fn display_and_debug_do_not_show_the_source_text() {
        let leak = "https://host/o?token=ya29.fake-token&sig=abc";
        let external = app_error!(
            code = "ENV_SECRET",
            "cannot connect",
            source = io::Error::other(leak),
        );
        let top = app_error!(
            code = "ENV_MISSING",
            "outer",
            source = app_error!(
                code = "ENV_INVALID",
                "inner",
                source = app_error!(
                    code = "ENV_SECRET",
                    "cannot connect",
                    source = io::Error::other(leak),
                ),
            ),
        );
        for error in [&external, &top] {
            for text in [
                error.to_string(),
                format!("{error:?}"),
                format!("{error:#?}"),
                String::from(error),
            ] {
                assert!(!text.contains("fake-token"), "{text}");
                assert!(!text.contains("token="), "{text}");
                assert!(!text.contains("sig=abc"), "{text}");
            }
        }
        for node in top.app_error_chain() {
            assert!(!node.message().contains("fake-token"), "{}", node.message());
        }
        let root = top.app_error_chain().last().unwrap();
        assert_eq!(root.code(), "ENV_SECRET");
        assert_eq!(root.message(), "cannot connect");
        let io_error = Error::source(root)
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap();
        assert_eq!(io_error.kind(), io::ErrorKind::Other);
        let debug = format!("{top:?}");
        assert!(
            debug.contains("ENV_MISSING") && debug.contains("outer"),
            "{debug}"
        );
    }

    #[test]
    fn display_shows_the_current_message_only() {
        let root = app_error!(code = "ENV_INVALID", "port is not a number");
        let top = app_error!(code = "ENV_MISSING", "app cannot start", source = root);
        assert_eq!(top.to_string(), "app cannot start");
    }

    #[test]
    fn display_of_one_exception_has_no_trace() {
        let error = app_error!(code = "ENV_MISSING", "APP_KEY is required");
        assert_eq!(error.to_string(), "APP_KEY is required");
        assert!(Error::source(&error).is_none());
    }

    #[derive(Debug)]
    struct Outer(io::Error);

    impl fmt::Display for Outer {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "outer https://h/o?token=fake-token")
        }
    }

    impl Error for Outer {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            Some(&self.0)
        }
    }

    #[test]
    fn an_external_source_keeps_its_cause_and_hides_its_text() {
        let leak = io::Error::new(io::ErrorKind::NotFound, "https://h/o?token=fake-token");
        let error = app_error!(code = "ENV_SECRET", "x", source = Outer(leak));
        assert!(error.source_app_error().is_none());
        assert_eq!(error.app_error_chain().count(), 1);
        let outer = Error::source(&error)
            .unwrap()
            .downcast_ref::<Outer>()
            .unwrap();
        let io_error = Error::source(outer)
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap();
        assert_eq!(io_error.kind(), io::ErrorKind::NotFound);
        assert!(!error.to_string().contains("fake-token"));
        assert!(!format!("{error:?}").contains("fake-token"));
        assert!(!String::from(&error).contains("fake-token"));
        for node in error.app_error_chain() {
            assert!(!node.message().contains("fake-token"));
        }
    }

    #[test]
    fn log_text_has_every_message_with_its_code_and_location() {
        let root = app_error!(code = "ENV_INVALID", "port is not a number");
        let line = line!() - 1;
        let top = app_error!(code = "ENV_MISSING", "app cannot start", source = root);
        let top_line = line!() - 1;
        let external_line = line!() + 1;
        let external = app_error!(
            code = "ENV_SECRET",
            "cannot connect",
            source = io::Error::other("refused"),
        );
        let file = file!();
        assert_eq!(
            String::from(&top),
            format!(
                "0: ERROR [ENV_MISSING] app cannot start at {file}:{top_line}\n1: ERROR [ENV_INVALID] port is not a number at {file}:{line}"
            )
        );
        let external_text = String::from(&external);
        assert_eq!(
            external_text,
            format!("0: ERROR [ENV_SECRET] cannot connect at {file}:{external_line}")
        );
        assert!(!external_text.contains("refused"));
    }
}
