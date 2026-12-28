pub mod constant;
mod export;
pub mod ext;

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::AstKind;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::Class;
use oxc_ast::ast::ClassBody;
use oxc_ast::ast::ClassElement;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Function;
use oxc_ast::ast::ImportDeclaration;
use oxc_ast::ast::PropertyKey;
use oxc_ast::ast::Statement;
use oxc_ast::ast::StringLiteral;
use oxc_ast::ast::VariableDeclarationKind;
use oxc_parser::Parser;
use oxc_semantic::Semantic;
use oxc_semantic::SemanticBuilder;
use oxc_span::GetSpan;
use oxc_span::SourceType;

use crate::file::ts::constant::Const;

thread_local! {
    // The allocator owns the source text and the tree of each file. It is leaked, so that each tree has the `'static`
    // lifetime: the lint keeps each tree until it exits, and the process frees the memory at its end. It is a
    // thread-local value because an `Allocator` cannot be shared between threads.
    static ALLOCATOR: &'static Allocator = Box::leak(Box::default());
}

/// The tree of a `.ts` or `.tsx` file, as oxc gives it.
pub struct TsFile {
    pub semantic: Semantic<'static>,
    pub is_tsx: bool,
}

impl TsFile {
    pub fn parse(path: &Path, source: &str) -> Result<Self, String> {
        let source_type = SourceType::from_path(path).map_err(|error| error.to_string())?;
        let allocator = ALLOCATOR.with(|allocator| *allocator);
        let source = allocator.alloc_str(source);
        let parsed = Parser::new(allocator, source, source_type).parse();
        if parsed.fatal_error {
            return Err("The parser cannot read this file.".to_owned());
        }
        let program = allocator.alloc(parsed.program);
        let semantic = SemanticBuilder::new().with_build_nodes(true).build(program).semantic;
        Ok(Self {
            semantic,
            is_tsx: source_type.is_jsx(),
        })
    }

    /// All top-level declarations.
    ///
    /// Returns `(is_exported, declaration)` for each one.
    pub fn declarations(&self) -> impl Iterator<Item = (bool, &Declaration<'static>)> {
        self.semantic.nodes().program().body.iter().filter_map(|statement| {
            if let Statement::ExportDeclaration(export) = statement {
                Some((true, &export.declaration))
            } else {
                statement.as_declaration().map(|declaration| (false, declaration))
            }
        })
    }

    /// All top-level `function x() {}`.
    ///
    /// Returns `(is_exported, function)` for each one.
    pub fn functions(&self) -> impl Iterator<Item = (bool, &Function<'static>)> {
        self.declarations().filter_map(|(exported, declaration)| {
            let Declaration::FunctionDeclaration(function) = declaration else { return None };
            Some((exported, &**function))
        })
    }

    /// All top-level `const` with a name and a value. Skips a destructured `const` and a `declare const`.
    pub fn consts(&self) -> impl Iterator<Item = Const<'_>> {
        self.declarations()
            .filter_map(|(exported, declaration)| {
                let Declaration::VariableDeclaration(variables) = declaration else { return None };
                (variables.kind == VariableDeclarationKind::Const && !variables.declare).then_some((exported, variables))
            })
            .flat_map(|(exported, variables)| {
                variables.declarations.iter().filter_map(move |declarator| {
                    let BindingPattern::BindingIdentifier(id) = &declarator.id else { return None };
                    let value = declarator.init.as_ref()?;
                    Some(Const { exported, declarator, id, value })
                })
            })
    }

    /// All `export class X {}` that have only `static` members. Skips an empty class.
    ///
    /// Returns `(class, class_name)` for each one.
    pub fn exported_static_classes(&self) -> impl Iterator<Item = (&Class<'static>, &'static str)> {
        let is_static =
            |member: &ClassElement| matches!(member, ClassElement::MethodDefinition(method) if method.r#static) || matches!(member, ClassElement::PropertyDefinition(property) if property.r#static);
        self.declarations().filter_map(move |(exported, declaration)| {
            let Declaration::ClassDeclaration(class) = declaration else { return None };
            let members = &class.body.body;
            let name = class.id.as_ref()?.name.as_str();
            (exported && !members.is_empty() && members.iter().all(is_static)).then_some((&**class, name))
        })
    }

    /// The body of each class in the file, also of a nested class and a class expression.
    pub fn class_bodies(&self) -> impl Iterator<Item = &ClassBody<'static>> {
        self.semantic
            .nodes()
            .iter()
            .filter_map(|node| if let AstKind::ClassBody(body) = node.kind() { Some(body) } else { None })
    }

    /// All `export function X(): JSX.Element {}`.
    ///
    /// `no-assigned-function` and `component-signature` make each component have this form: a function declaration with its return type.
    pub fn exported_components(&self) -> impl Iterator<Item = &Function<'static>> {
        self.functions().filter_map(|(exported, function)| (exported && self.is_component(function)).then_some(function))
    }

    /// If the function declares the return type `JSX.Element`.
    pub fn is_component(&self, function: &Function<'static>) -> bool {
        self.return_type(function) == Some("JSX.Element")
    }

    /// The name of the only exported component. The file can also have different exports.
    pub fn only_component(&self) -> Option<&'static str> {
        let mut components = self.exported_components();
        let component = components.next()?.id.as_ref()?;
        components.next().is_none().then_some(component.name.as_str())
    }

    /// The name of the class or the function that is the only export of the file. An export of a type is not counted.
    pub fn only_export(&self) -> Option<&'static str> {
        if let [export] = export::exports(self.semantic.nodes().program()).as_slice() {
            *export
        } else {
            None
        }
    }

    /// All import statements.
    ///
    /// Returns `(import, import_path)` for each one. The path of `import "./a.css";` is `./a.css`.
    pub fn imports(&self) -> impl Iterator<Item = (&ImportDeclaration<'static>, &'static str)> {
        self.semantic.nodes().program().body.iter().filter_map(|statement| {
            let Statement::ImportDeclaration(import) = statement else { return None };
            Some((&**import, self.string(&import.source)))
        })
    }

    /// The source text of the node.
    pub fn text(&self, node: &impl GetSpan) -> &'static str {
        node.span().source_text(self.semantic.source_text())
    }

    /// The return type as written, such as `JSX.Element`.
    pub fn return_type(&self, function: &Function<'static>) -> Option<&'static str> {
        Some(self.text(&function.return_type.as_ref()?.type_annotation))
    }

    /// Returns the source text between the quotes. Escapes stay as written.
    pub fn string(&self, literal: &StringLiteral) -> &'static str {
        literal.span.shrink(1).source_text(self.semantic.source_text())
    }

    /// Returns `a` for `{ a: 1 }` and `{ "a": 1 }`, or `None` for other keys, such as `#a` and `[a]`.
    pub fn property_name(&self, key: &PropertyKey<'static>) -> Option<&'static str> {
        if let PropertyKey::StaticIdentifier(identifier) = key {
            Some(identifier.name.as_str())
        } else if let PropertyKey::StaticStringLiteral(literal) = key {
            Some(self.string(literal))
        } else {
            None
        }
    }

    /// Converts a byte offset to a position in the file.
    ///
    /// Returns `(line, column)`. Both start at 1, and the column counts characters.
    /// It scans from the start of the file on each call, because only diagnostics use it.
    pub fn position(&self, offset: u32) -> (u32, u32) {
        let before = self.semantic.source_text().get(..offset as usize).unwrap_or_default();
        let line = before.bytes().filter(|byte| *byte == b'\n').count();
        let column = before.rsplit('\n').next().map_or(0, |text| text.chars().count());
        (line as u32 + 1, column as u32 + 1)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::TsFile;

    #[test]
    fn file_that_the_parser_cannot_read_is_an_error() {
        assert_eq!(TsFile::parse(Path::new("a.ts"), "const a = (;").err().as_deref(), Some("The parser cannot read this file."));
        assert!(TsFile::parse(Path::new("a.css"), "").is_err());
    }

    #[test]
    fn text_and_return_type_are_the_source_as_written() {
        let file = TsFile::parse(Path::new("a.ts"), "function a(): JSX.Element {}\nfunction b() {}").unwrap();
        let functions: Vec<_> = file.functions().map(|(_, function)| function).collect();
        assert_eq!(file.text(functions[1]), "function b() {}");
        assert_eq!(functions.iter().map(|function| file.return_type(function)).collect::<Vec<_>>(), [Some("JSX.Element"), None]);
    }

    #[test]
    fn position_is_the_line_and_the_column_in_characters_from_one() {
        let file = TsFile::parse(Path::new("a.ts"), "ab\néc\n").unwrap();
        let positions = [0, 1, 2, 3, 5, 6, 7].map(|offset| file.position(offset));
        assert_eq!(positions, [(1, 1), (1, 2), (1, 3), (2, 1), (2, 2), (2, 3), (3, 1)]);
        assert_eq!(file.semantic.source_text(), "ab\néc\n");
    }

    #[test]
    fn declarations_and_functions_are_only_at_the_top_level() {
        let file = TsFile::parse(Path::new("a.ts"), "export function a() { function b() {} }\nfunction c() {}\nexport class D {}\nc();").unwrap();
        assert_eq!(file.declarations().map(|(exported, _)| exported).collect::<Vec<_>>(), [true, false, true]);
        let functions: Vec<_> = file.functions().map(|(exported, function)| (exported, function.id.as_ref().unwrap().name.as_str())).collect();
        assert_eq!(functions, [(true, "a"), (false, "c")]);
    }

    #[test]
    fn consts_have_a_name_and_a_value() {
        let source = "export const a = 1, b = 2;\nconst {c} = d;\nlet e = 1;\ndeclare const f: number;\nconst g = 1;";
        let file = TsFile::parse(Path::new("a.ts"), source).unwrap();
        let consts: Vec<_> = file.consts().map(|constant| (constant.exported, constant.id.name.as_str())).collect();
        assert_eq!(consts, [(true, "a"), (true, "b"), (false, "g")]);
    }

    #[test]
    fn exported_static_classes_have_only_static_members() {
        let source = "\
export class A { static a = 1; static b() {} }
class B { static a = 1; }
export class C { static a = 1; b() {} }
export class D {}
";
        let file = TsFile::parse(Path::new("a.ts"), source).unwrap();
        assert_eq!(file.exported_static_classes().map(|(_, name)| name).collect::<Vec<_>>(), ["A"]);
        assert_eq!(file.class_bodies().count(), 4);
    }

    #[test]
    fn is_component_reads_only_the_return_type_as_written() {
        let file = TsFile::parse(Path::new("a.tsx"), "function A(): JSX.Element {}\nfunction b(): JSXElement {}\nfunction c() {}").unwrap();
        assert_eq!(file.functions().map(|(_, function)| file.is_component(function)).collect::<Vec<_>>(), [true, false, false]);
    }

    #[test]
    fn only_component_is_the_name_of_one_exported_component() {
        let only = |source: &str| TsFile::parse(Path::new("a.tsx"), source).unwrap().only_component();
        let component = "export function A(): JSX.Element {}\n";
        assert_eq!(only(&format!("{component}function B(): JSX.Element {{}}\nexport function c(): string {{}}\n")), Some("A"));
        assert_eq!(only(&format!("{component}export function B(): JSX.Element {{}}\n")), None);
        assert_eq!(only(""), None);
    }

    #[test]
    fn only_export_is_the_name_of_the_export() {
        let only = |source: &str| TsFile::parse(Path::new("a.ts"), source).unwrap().only_export();
        assert_eq!(only("export class A {}\nexport type B = 1;"), Some("A"));
        assert_eq!(only("export class A {}\nexport const b = 1;"), None);
        assert_eq!(only("export const b = 1;"), None);
    }

    #[test]
    fn imports_have_the_path_between_the_quotes() {
        let file = TsFile::parse(Path::new("a.ts"), "import \"./a.css\";\nimport {b} from 'b';\nexport {c} from \"c\";").unwrap();
        assert_eq!(file.imports().map(|(_, path)| path).collect::<Vec<_>>(), ["./a.css", "b"]);
    }

    #[test]
    fn property_name_is_only_of_a_plain_key() {
        let file = TsFile::parse(Path::new("a.ts"), "class A { a = 1; \"b\" = 2; #c = 3; [d] = 4; }").unwrap();
        let body = file.class_bodies().next().unwrap();
        let names: Vec<_> = body.body.iter().map(|member| file.property_name(member.property_key().unwrap())).collect();
        assert_eq!(names, [Some("a"), Some("b"), None, None]);
    }
}
