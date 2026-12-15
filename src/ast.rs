#[derive(Debug, PartialEq, Clone)]
pub struct Expression {
    pub kind: ExpressionKind,
    pub line: usize,
    pub column: usize,
}

// EXPRESSIONS

#[derive(Debug, PartialEq, Clone)]
pub enum ExpressionKind {
    Literal {
        value: LiteralValue,
    },
    /*
    On ne peut pas mettre une Expression dans une Expression avec Rust, on a l'erreur "recursive type Expression has infinite size"
    Rust doit connaitre la taille de chaque élément
    Box<Expression> -> un pointeur vers l'expression avec uniquement lui comme propriétaire
    */
    Binary {
        left: Box<Expression>,
        operator: BinaryOperator,
        right: Box<Expression>,
    },
    Logical {
        left: Box<Expression>,
        operator: LogicalOperator,
        right: Box<Expression>,
    },
    Unary {
        operator: UnaryOperator,
        right: Box<Expression>,
    },
    Variable {
        name: String,
    },
    VariableAssignment {
        name: String,
        value: Box<Expression>,
    },
    Array {
        values: Vec<Expression>,
    },
    FunctionCall {
        callee: Box<Expression>,
        arguments: Vec<Expression>,
    },
    PropertyGet {
        object: Box<Expression>,
        name: String,
    },
    PropertySet {
        object: Box<Expression>,
        name: String,
        value: Box<Expression>,
    },
    Match {
        subject: Box<Expression>,
        cases: Vec<MatchCase>,
    },
}

#[derive(Debug, PartialEq, Clone)]
pub struct MatchCase {
    pub pattern: MatchPattern,
    pub guard: Option<Expression>,
    pub result: Expression,
}

#[derive(Debug, PartialEq, Clone)]
pub enum MatchPattern {
    // case 6, case "X", case null
    Literal { value: LiteralValue },
    // case _
    Default,
    // case x if x > 10
    Binding { name: String },
    // case 1 | 2 | 3 | 4
    Or { values: Vec<MatchPattern> },
}

#[derive(Debug, PartialEq, Clone)]
pub enum LiteralValue {
    Int(i64),
    Float(f64),
    String(String),
    Boolean(bool),
    Null,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum BinaryOperator {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum UnaryOperator {
    Negate,
    Not,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum LogicalOperator {
    And,
    Or,
}

// STATEMENTS

#[derive(Debug, PartialEq, Clone)]
pub struct Statement {
    pub kind: StatementKind,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, PartialEq, Clone)]
pub enum StatementKind {
    Expression {
        expression: Expression,
    },
    Var {
        name: String,
        initializer: Option<Expression>,
    },
    If {
        condition: Expression,
        then_branch: Box<Statement>,
        else_branch: Option<Box<Statement>>,
    },
    While {
        condition: Expression,
        body: Box<Statement>,
    },
    For {
        variable: String,
        iterable: Expression,
        body: Box<Statement>,
    },
    Block {
        statements: Vec<Statement>,
    },
    Return {
        value: Option<Expression>,
    },
}

// PROGRAM

#[derive(Debug, PartialEq, Clone)]
pub struct Import {
    pub path: String,
    pub line: usize,
    pub column: usize,
}
#[derive(Debug, PartialEq, Clone)]
pub struct Program {
    pub imports: Vec<Import>,
    pub game: GameDeclaration,
    pub functions: Vec<FunctionDeclaration>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Module {
    pub imports: Vec<Import>,
    pub functions: Vec<FunctionDeclaration>,
}

// fun nom(a, b) { ... } : uniquement au niveau du fichier (pas de fonctions imbriquées)
#[derive(Debug, PartialEq, Clone)]
pub struct FunctionDeclaration {
    pub name: String,
    pub parameters: Vec<String>,
    pub body: Vec<Statement>,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, PartialEq, Clone)]
pub struct GameDeclaration {
    pub name: String,
    pub setup: Vec<Statement>,
    pub input: Vec<Statement>,
    pub rules: Option<Phase>,
    pub play: Phase,
    pub end: Phase,
}

// Phase qui peut recevoir le coup du joueur : rules(coup), play(coup), end(coup)
// Au plus un paramètre (le coup), facultatif : `end { ... }` est valide
#[derive(Debug, PartialEq, Clone)]
pub struct Phase {
    pub parameter: Option<String>,
    pub body: Vec<Statement>,
}
