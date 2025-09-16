/*
includes.rs
- Handles data structures and helper functions
    used by other files to make the code simpler to read, understand,
    handle.
*/

#![allow(non_snake_case)]
#[derive(Debug)]
pub enum Token {
    Identifer(String),
    Number(String),
    Symbol(String),
    Keyword(String)
}

#[derive(Debug)]
pub enum Expression {
    Number(String),
    Idenitfer(String),
    BinaryOperation {
        left: Box<Expression>,
        operation: String,
        right: Box<Expression>
    }
}

#[derive(Debug)]
pub enum Statement {
    VariableDeclaration {
        type_name: String,
        var_name: String,
        value: Expression
    }
}

#[derive(Debug)]
pub struct Program {
    pub statements: Vec<Statement>
}

const SYMBOLS: &[char] = &['(', ')', '{', '}',
    '[', ']', '!', '@', '#', '$', '#', '&', '*', '-',
    '+', '=', ';', ',', '.', '>', '<', '?', '/', '|', ':', '\"', '\'', ];

const MULTI_CHAR_SYMBOLS: &[&str] = &[
    "==", "!=", "<=", ">=", "&&", "||", "++", "--", "+=", "-+", "*=", "/="
];

const KEYWORDS: &[&str] = &[
    "abstract",
    "as",
    "base",
    "bool",
    "break",
    "byte",
    "case",
    "catch",
    "char",
    "checked",
    "class",
    "const",
    "continue",
    "decimal",
    "default",
    "delegate",
    "do",
    "double",
    "else",
    "enum",
    "event",
    "explicit",
    "extern",
    "false",
    "finally",
    "fixed",
    "float",
    "for",
    "foreach",
    "goto",
    "if",
    "implicit",
    "in",
    "int",
    "interface",
    "internal",
    "is",
    "lock",
    "long",
    "namespace",
    "new",
    "null",
    "object",
    "operator",
    "out",
    "override",
    "params",
    "private",
    "protected",
    "public",
    "readonly",
    "ref",
    "return",
    "sbyte",
    "sealed",
    "short",
    "sizeof",
    "stackalloc",
    "static",
    "string",
    "struct",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "typeof",
    "uint",
    "ulong",
    "uchecked",
    "unsafe",
    "ushort",
    "using",
    "virtual",
    "void",
    "volatile",
    "while"
];

pub fn IsSymbol(character: char) -> bool {
    return SYMBOLS.contains(&character);
}

pub fn IsNumber(token: &str) -> bool {
    return (token.parse::<i64>().is_ok() || token.parse::<f64>().is_ok());
}

pub fn IsKeyword(word: &str) -> bool {
    return KEYWORDS.contains(&word);
}

pub fn IsMulti_CharSymbol(characters: &str) -> bool {
    return MULTI_CHAR_SYMBOLS.contains(&characters);
}