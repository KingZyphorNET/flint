use flint_source::Span;

/// The root syntax tree produced by the parser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ast {
    pub module: Module,
}

/// A Flint module containing top-level declarations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    pub name: Option<Identifier>,
    pub items: Vec<Item>,
    pub span: Span,
}

/// An identifier and the source location of its spelling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identifier {
    pub name: String,
    pub span: Span,
}

/// Visibility of a top-level declaration or member.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Visibility {
    #[default]
    Private,
    Public,
}

/// A top-level declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub visibility: Visibility,
    pub kind: ItemKind,
    pub span: Span,
}

/// The kinds of top-level declarations supported by Flint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemKind {
    Module(ModuleDecl),
    Import(ImportDecl),
    Function(FunctionDecl),
    Constant(ConstantDecl),
    Struct(StructDecl),
    Enum(EnumDecl),
    TypeAlias(TypeAliasDecl),
}

/// A module declaration, such as `mod application`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDecl {
    pub name: Identifier,
}

/// An import declaration, such as `use std.io as io`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportDecl {
    pub path: Path,
    pub alias: Option<Identifier>,
}

/// A dotted path, such as `std.io.println`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path {
    pub segments: Vec<Identifier>,
    pub span: Span,
}

/// A function declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionDecl {
    pub is_unsafe: bool,
    pub name: Identifier,
    pub generic_params: Vec<GenericParam>,
    pub params: Vec<Parameter>,
    pub return_type: Option<TypeExpr>,
    pub body: Block,
}

/// A generic parameter declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenericParam {
    pub name: Identifier,
    pub span: Span,
}

/// A function parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    pub name: Identifier,
    pub ty: TypeExpr,
    pub span: Span,
}

/// A constant declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstantDecl {
    pub name: Identifier,
    pub ty: Option<TypeExpr>,
    pub value: Expr,
}

/// A structure declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructDecl {
    pub name: Identifier,
    pub generic_params: Vec<GenericParam>,
    pub fields: Vec<StructField>,
}

/// A field in a structure declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructField {
    pub visibility: Visibility,
    pub name: Identifier,
    pub ty: TypeExpr,
    pub span: Span,
}

/// An enumeration declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumDecl {
    pub name: Identifier,
    pub generic_params: Vec<GenericParam>,
    pub variants: Vec<EnumVariant>,
}

/// An enumeration variant.
///
/// `fields` supports variants with associated values. A field with a name
/// represents a named field; a field without a name represents a positional
/// field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumVariant {
    pub name: Identifier,
    pub fields: Vec<EnumVariantField>,
    pub span: Span,
}

/// An associated field of an enumeration variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumVariantField {
    pub name: Option<Identifier>,
    pub ty: TypeExpr,
    pub span: Span,
}

/// A type alias declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeAliasDecl {
    pub name: Identifier,
    pub generic_params: Vec<GenericParam>,
    pub ty: TypeExpr,
}

/// A type expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeExpr {
    pub kind: TypeKind,
    pub span: Span,
}

/// The supported forms of type expressions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeKind {
    /// A named type, optionally with generic arguments.
    ///
    /// Examples: `i32`, `String`, `Array<u8>`, `std.io.Error`.
    Path {
        path: Path,
        arguments: Vec<TypeExpr>,
    },

    /// A dynamically sized array type, such as `Array<i32>`.
    Array(Box<TypeExpr>),

    /// A fixed-size array type, such as `[i32; 4]`.
    FixedArray {
        element_type: Box<TypeExpr>,
        length: Box<Expr>,
    },

    /// A tuple type, such as `(i32, String)`.
    Tuple(Vec<TypeExpr>),

    /// A function type, such as `fn(i32, i32): i32`.
    Function {
        params: Vec<TypeExpr>,
        return_type: Option<Box<TypeExpr>>,
    },
}

/// A block containing statements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub statements: Vec<Statement>,
    pub span: Span,
}

/// A statement in a function or control-flow block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Statement {
    pub kind: StatementKind,
    pub span: Span,
}

/// The supported statement forms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatementKind {
    /// An immutable `let` or mutable `var` binding.
    Let {
        mutable: bool,
        name: Identifier,
        ty: Option<TypeExpr>,
        value: Option<Expr>,
    },

    /// An assignment or compound assignment.
    Assign {
        target: Expr,
        operator: AssignmentOperator,
        value: Expr,
    },

    /// An expression used as a statement.
    Expression(Expr),

    /// A return statement. No value represents a unit return.
    Return(Option<Expr>),

    /// An if / else-if / else statement.
    If {
        branches: Vec<IfBranch>,
        else_block: Option<Block>,
    },

    /// A while loop.
    While {
        condition: Expr,
        body: Block,
    },

    /// A for loop over an iterable expression.
    For {
        binding: Identifier,
        iterable: Expr,
        body: Block,
    },

    /// A match statement.
    Match {
        value: Expr,
        arms: Vec<MatchArm>,
    },

    /// An explicitly marked unsafe block.
    Unsafe(Block),

    Break,
    Continue,
}

/// One condition and body in an if / else-if chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IfBranch {
    pub condition: Expr,
    pub body: Block,
    pub span: Span,
}

/// One arm of a match statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub body: Block,
    pub span: Span,
}

/// A pattern used by a match arm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    pub kind: PatternKind,
    pub span: Span,
}

/// Supported match patterns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatternKind {
    /// The `_` wildcard pattern.
    Wildcard,

    /// A binding pattern.
    Binding(Identifier),

    /// A literal pattern.
    Literal(Literal),

    /// A path pattern, such as `Option.Some`.
    Path(Path),

    /// A tuple pattern.
    Tuple(Vec<Pattern>),
}

/// An expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

/// The supported expression forms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprKind {
    Literal(Literal),

    /// A reference to a named value or dotted path.
    Path(Path),

    /// An array literal.
    Array(Vec<Expr>),

    /// A tuple expression.
    Tuple(Vec<Expr>),

    /// A function or constructor-style call.
    ///
    /// Named arguments are retained in the AST. Later semantic analysis can
    /// determine whether the callee denotes a function or a structure type.
    Call {
        callee: Box<Expr>,
        arguments: Vec<CallArgument>,
    },

    /// Access to a field or member.
    Field {
        object: Box<Expr>,
        field: Identifier,
    },

    /// Indexing, such as `values[index]`.
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
    },

    /// A unary operation.
    Unary {
        operator: UnaryOperator,
        operand: Box<Expr>,
    },

    /// A binary operation.
    Binary {
        left: Box<Expr>,
        operator: BinaryOperator,
        right: Box<Expr>,
    },
}

/// An argument in a function or constructor-style call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallArgument {
    pub name: Option<Identifier>,
    pub value: Expr,
    pub span: Span,
}

/// Literal values.
///
/// Numeric literals retain their original source spelling. This preserves
/// radix prefixes, separators, and exponent notation for later validation
/// and type inference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Literal {
    Integer(String),
    Float(String),
    String(String),
    Character(char),
    Boolean(bool),
}

/// Unary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOperator {
    Negate,
    LogicalNot,
    BitwiseNot,
}

/// Binary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,

    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,

    LogicalAnd,
    LogicalOr,

    BitwiseAnd,
    BitwiseOr,
    BitwiseXor,
    ShiftLeft,
    ShiftRight,
}

/// Assignment operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignmentOperator {
    Assign,
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    BitwiseAnd,
    BitwiseOr,
    BitwiseXor,
    ShiftLeft,
    ShiftRight,
}

#[cfg(test)]
mod tests {
    use super::*;
    use flint_source::SourceId;

    fn test_span() -> Span {
        Span::new(SourceId(0), 0, 0)
    }

    fn identifier(name: &str) -> Identifier {
        Identifier {
            name: name.to_owned(),
            span: test_span(),
        }
    }

    #[test]
    fn creates_an_empty_module() {
        let module = Module {
            name: None,
            items: Vec::new(),
            span: test_span(),
        };

        assert!(module.items.is_empty());
        assert!(module.name.is_none());
    }

    #[test]
    fn represents_a_function_declaration() {
        let function = FunctionDecl {
            is_unsafe: false,
            name: identifier("main"),
            generic_params: Vec::new(),
            params: Vec::new(),
            return_type: None,
            body: Block {
                statements: Vec::new(),
                span: test_span(),
            },
        };

        assert_eq!(function.name.name, "main");
        assert!(!function.is_unsafe);
        assert!(function.params.is_empty());
        assert!(function.return_type.is_none());
    }

    #[test]
    fn represents_public_visibility() {
        let item = Item {
            visibility: Visibility::Public,
            kind: ItemKind::Module(ModuleDecl {
                name: identifier("application"),
            }),
            span: test_span(),
        };

        assert_eq!(item.visibility, Visibility::Public);
    }

    #[test]
    fn represents_a_dotted_path() {
        let path = Path {
            segments: vec![identifier("std"), identifier("io")],
            span: test_span(),
        };

        assert_eq!(path.segments.len(), 2);
        assert_eq!(path.segments[0].name, "std");
        assert_eq!(path.segments[1].name, "io");
    }

    #[test]
    fn represents_generic_type_arguments() {
        let ty = TypeExpr {
            kind: TypeKind::Path {
                path: Path {
                    segments: vec![identifier("Array")],
                    span: test_span(),
                },
                arguments: vec![TypeExpr {
                    kind: TypeKind::Path {
                        path: Path {
                            segments: vec![identifier("u8")],
                            span: test_span(),
                        },
                        arguments: Vec::new(),
                    },
                    span: test_span(),
                }],
            },
            span: test_span(),
        };

        assert!(matches!(
            ty.kind,
            TypeKind::Path {
                ref arguments,
                ..
            } if arguments.len() == 1
        ));
    }

    #[test]
    fn represents_fixed_array_types() {
        let ty = TypeExpr {
            kind: TypeKind::FixedArray {
                element_type: Box::new(TypeExpr {
                    kind: TypeKind::Path {
                        path: Path {
                            segments: vec![identifier("i32")],
                            span: test_span(),
                        },
                        arguments: Vec::new(),
                    },
                    span: test_span(),
                }),
                length: Box::new(Expr {
                    kind: ExprKind::Literal(Literal::Integer("4".to_owned())),
                    span: test_span(),
                }),
            },
            span: test_span(),
        };

        assert!(matches!(ty.kind, TypeKind::FixedArray { .. }));
    }

    #[test]
    fn preserves_numeric_literal_spelling() {
        let integer = Literal::Integer("0xFF_FF".to_owned());
        let float = Literal::Float("1.25e-3".to_owned());

        assert_eq!(integer, Literal::Integer("0xFF_FF".to_owned()));
        assert_eq!(float, Literal::Float("1.25e-3".to_owned()));
    }

    #[test]
    fn represents_named_call_arguments() {
        let argument = CallArgument {
            name: Some(identifier("health")),
            value: Expr {
                kind: ExprKind::Literal(Literal::Integer("100".to_owned())),
                span: test_span(),
            },
            span: test_span(),
        };

        assert_eq!(argument.name.as_ref().unwrap().name, "health");
    }

    #[test]
    fn represents_mutable_bindings() {
        let statement = Statement {
            kind: StatementKind::Let {
                mutable: true,
                name: identifier("health"),
                ty: None,
                value: Some(Expr {
                    kind: ExprKind::Literal(Literal::Integer("100".to_owned())),
                    span: test_span(),
                }),
            },
            span: test_span(),
        };

        assert!(matches!(
            statement.kind,
            StatementKind::Let { mutable: true, .. }
        ));
    }

    #[test]
    fn represents_binary_expressions() {
        let expression = Expr {
            kind: ExprKind::Binary {
                left: Box::new(Expr {
                    kind: ExprKind::Literal(Literal::Integer("2".to_owned())),
                    span: test_span(),
                }),
                operator: BinaryOperator::Add,
                right: Box::new(Expr {
                    kind: ExprKind::Literal(Literal::Integer("3".to_owned())),
                    span: test_span(),
                }),
            },
            span: test_span(),
        };

        assert!(matches!(
            expression.kind,
            ExprKind::Binary {
                operator: BinaryOperator::Add,
                ..
            }
        ));
    }

    #[test]
    fn represents_control_flow_statements() {
        let statement = Statement {
            kind: StatementKind::If {
                branches: vec![IfBranch {
                    condition: Expr {
                        kind: ExprKind::Literal(Literal::Boolean(true)),
                        span: test_span(),
                    },
                    body: Block {
                        statements: Vec::new(),
                        span: test_span(),
                    },
                    span: test_span(),
                }],
                else_block: None,
            },
            span: test_span(),
        };

        assert!(matches!(statement.kind, StatementKind::If { .. }));
    }

    #[test]
    fn represents_match_patterns() {
        let pattern = Pattern {
            kind: PatternKind::Wildcard,
            span: test_span(),
        };

        assert!(matches!(pattern.kind, PatternKind::Wildcard));
    }

    #[test]
    fn defaults_visibility_to_private() {
        assert_eq!(Visibility::default(), Visibility::Private);
    }
}
