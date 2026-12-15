// Plust.g4 — grammaire ANTLR4 du langage Plust (MVP).
//
// Cette grammaire est celle du parser "bootstrap" (story #03) : générée par le
// tool ANTLR (fork antlr4rust, voir scripts/gen-antlr.sh), elle alimente un
// parser jetable qui sert d'oracle de test face au parser manuel du frontend.
//
// Elle reflète le contrat d'AST (src/ast.rs) et les décisions lexicales
// (DECISIONS.md + src/lexer.rs) : mêmes mots-clés, mêmes opérateurs, mêmes
// règles pour les nombres, les chaînes et les commentaires.

grammar Plust;

// ============================================================
// PROGRAMME
// ============================================================

importDecl
    : 'import' STRING ';'
    ;

program
    : importDecl* gameDeclaration functionDeclaration* EOF
    ;

module
    : importDecl* functionDeclaration* EOF
    ;

gameDeclaration
    : 'game' IDENTIFIER '{' phase* '}'
    ;

// setup, input, play et end sont obligatoires (validé au lowering), seul rules est optionnel.
// Le paramètre de phase (le coup) n'existe que pour rules/play/end, facultatif.
phase
    : 'setup' block       # SetupPhase
    | 'input' block       # InputPhase
    | 'rules' ('(' IDENTIFIER ')')? block # RulesPhase
    | 'play'  ('(' IDENTIFIER ')')? block # PlayPhase
    | 'end'   ('(' IDENTIFIER ')')? block # EndPhase
    ;

functionDeclaration
    : 'fun' IDENTIFIER '(' parameters? ')' block
    ;

parameters
    : IDENTIFIER (',' IDENTIFIER)*
    ;

// ============================================================
// STATEMENTS
// ============================================================

block
    : '{' statement* '}'
    ;

statement
    : 'var' IDENTIFIER ('=' expr)? ';'                 # VarStatement
    | 'if' '(' expr ')' statement ('else' statement)?  # IfStatement
    | 'while' '(' expr ')' statement                   # WhileStatement
    | 'for' '(' IDENTIFIER 'in' expr ')' statement     # ForStatement
    | 'return' expr? ';'                               # ReturnStatement
    | block                                             # BlockStatement
    | expr ';'                                         # ExpressionStatement
    ;

// ============================================================
// EXPRESSIONS
// (alternatives ordonnées : la première a la précédence la plus forte)
// ============================================================

expr
    : expr '(' arguments? ')'               # CallExpr
    | expr '.' IDENTIFIER                   # PropertyGetExpr
    | '-' expr                              # NegateExpr
    | 'not' expr                            # NotExpr
    | expr ('*' | '/' | '%') expr           # MulDivExpr
    | expr ('+' | '-') expr                 # AddSubExpr
    | expr ('<' | '<=' | '>' | '>=') expr   # ComparisonExpr
    | expr ('==' | '!=') expr               # EqualityExpr
    | expr 'and' expr                       # LogicalAndExpr
    | expr 'or' expr                        # LogicalOrExpr
    | <assoc=right> expr '=' expr           # AssignExpr
    | primary                               # PrimaryExpr
    ;

arguments
    : expr (',' expr)*
    ;

primary
    : INT                     # IntLiteral
    | FLOAT                   # FloatLiteral
    | STRING                  # StringLiteral
    | 'true'                  # TrueLiteral
    | 'false'                 # FalseLiteral
    | 'null'                  # NullLiteral
    | IDENTIFIER              # VariablePrimary
    | '(' expr ')'            # ParenthesizedExpr
    | '[' arguments? ']'      # ArrayLiteral
    | matchExpr               # MatchPrimary
    ;

// match est une expr. Pas de séparateur entre les cas :
// `case ...` ou `}` termine naturellement l'expr du cas précédent.
matchExpr
    : 'match' '(' expr ')' '{' matchCase* '}'
    ;

matchCase
    : 'case' pattern ('if' expr)? '=>' expr
    ;

pattern
    : atomicPattern ('|' atomicPattern)*
    ;

atomicPattern
    : INT       # IntPattern
    | FLOAT     # FloatPattern
    | STRING    # StringPattern
    | 'true'    # TruePattern
    | 'false'   # FalsePattern
    | 'null'    # NullPattern
    | '_'       # DefaultPattern
    | IDENTIFIER # BindingPattern
    ;

// ============================================================
// LEXER
// ============================================================

// Nombres : FLOAT avant INT ; "3.14" est un seul token, "3." = INT puis DOT.
FLOAT : [0-9]+ '.' [0-9]+ ;
INT   : [0-9]+ ;

// Chaînes : pas d'échappement, peuvent s'étendre sur plusieurs lignes.
STRING : '"' (~'"')* '"' ;

// Commentaires : uniquement "//" (pas de commentaires bloc au MVP).
LINE_COMMENT : '//' ~[\r\n]* -> skip ;

WS : [ \t\r\n]+ -> skip ;

// Mots-clés (réservés partout, comme dans src/lexer.rs).
TRUE : 'true' ;
FALSE : 'false' ;
NULL : 'null' ;
AND : 'and' ;
OR : 'or' ;
IF : 'if' ;
ELSE : 'else' ;
FUN : 'fun' ;
VAR : 'var' ;
WHILE : 'while' ;
FOR : 'for' ;
IN : 'in' ;
NOT : 'not' ;
RETURN : 'return' ;
IMPORT : 'import' ;
MATCH : 'match' ;
CASE : 'case' ;
UNDERSCORE : '_' ;
GAME : 'game' ;
SETUP : 'setup' ;
INPUT : 'input' ;
RULES : 'rules' ;
PLAY : 'play' ;
END : 'end' ;

// Opérateurs : les plus longs d'abord (=> et == avant =, <= avant <, >= avant >).
FAT_ARROW : '=>' ;
EQUAL_EQUAL : '==' ;
BANG_EQUAL : '!=' ;
LESS_EQUAL : '<=' ;
GREATER_EQUAL : '>=' ;
EQUAL : '=' ;
LESS : '<' ;
GREATER : '>' ;

// Ponctuation.
LEFT_PAREN : '(' ;
RIGHT_PAREN : ')' ;
LEFT_BRACE : '{' ;
RIGHT_BRACE : '}' ;
LEFT_BRACKET : '[' ;
RIGHT_BRACKET : ']' ;
COMMA : ',' ;
DOT : '.' ;
SEMICOLON : ';' ;
PERCENT : '%' ;
PIPE : '|' ;
PLUS : '+' ;
MINUS : '-' ;
STAR : '*' ;
SLASH : '/' ;

IDENTIFIER : [\p{L}_] [\p{L}\p{N}_]* ;
