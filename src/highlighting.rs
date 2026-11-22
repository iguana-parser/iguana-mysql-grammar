//! The highlighting rules of MySQL (`iguana_runtime::highlight`). The
//! generated `lib.rs` declares this file as the module `highlighting`.

use iguana_runtime::{
    highlight::{Highlight, backslash_escapes},
    input::{Input, Span},
    serde::Serialize,
};

use crate::parse_tree::{ParseTree, Token};

/// The highlight groups of MySQL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(crate = "iguana_runtime::serde", rename_all = "lowercase")]
pub enum Group {
    Keyword,
    Operator,
    Comment,
    Number,
    String,
    #[serde(rename = "string.escape")]
    StringEscape,
    Function,
}

/// The names of the lexical rules for operators and punctuation. They are in
/// upper case like the keyword rules' names, so `token_rules` checks this list
/// before the upper-case test.
const SYMBOLS: &[&str] = &[
    "AT_AT_SIGN",
    "EQUAL",
    "ASSIGN",
    "NULL_SAFE_EQUAL",
    "GREATER_OR_EQUAL",
    "GREATER_THAN",
    "LESS_OR_EQUAL",
    "LESS_THAN",
    "NOT_EQUAL",
    "PLUS",
    "MINUS",
    "MULT",
    "DIV",
    "MOD",
    "LOGICAL_NOT",
    "BITWISE_NOT",
    "SHIFT_LEFT",
    "SHIFT_RIGHT",
    "LOGICAL_AND",
    "BITWISE_AND",
    "BITWISE_XOR",
    "LOGICAL_OR",
    "BITWISE_OR",
    "DOT",
    "COMMA",
    "SEMICOLON",
    "COLON",
    "OPEN_PAR",
    "CLOSE_PAR",
    "OPEN_CURLY",
    "CLOSE_CURLY",
    "UNDERLINE",
    "JSON_SEPARATOR",
    "JSON_UNQUOTED_SEPARATOR",
    "AT_SIGN",
    "PARAM_MARKER",
    "BACK_TICK",
    "SINGLE_QUOTE",
    "DOUBLE_QUOTE",
    "DOUBLE_DASH",
    "ML_COMMENT_HEAD",
    "ML_COMMENT_END",
];

/// Pushes the highlights of `token` from its terminal alone, for
/// `lexical_highlight` and for each token in `rules`.
///
/// The keywords are lexical rules that match their word in any case, such as
/// `SELECT = [sS] [eE] [lL] [eE] [cC] [tT]`, and their names are in upper
/// case. A token of a terminal with an upper-case name is therefore a
/// keyword, unless it is one of the `SYMBOLS` or a function call's start,
/// such as `COUNT(`. In the scan, a name that is also a keyword, such as
/// `name` or `status`, is a keyword.
pub fn token_rules(token: Token, input: &Input, highlights: &mut Vec<Highlight<Group>>) {
    let span = token.span();
    let terminal = token.kind.name();
    let mut push = |span: Span, group: Group| highlights.push(Highlight::new(span, group));
    match terminal {
        "IntegerLiteral"
        | "LongLiteral"
        | "UnsignedLongLiteral"
        | "DecimalLiteral"
        | "FloatLiteral"
        | "UnquotedHexLiteral"
        | "QuotedHexLiteral"
        | "UnquotedBinaryLiteral"
        | "QuotedBinaryLiteral" => push(span, Group::Number),
        // A quote written twice, `''`, is also an escape in MySQL, but it is
        // not colored.
        "SingleQuotedText" | "DoubleQuotedText" | "QuotedText" | "NationalText" => {
            push(span, Group::String);
            for escape in backslash_escapes(span, input.chars(span)) {
                push(escape, Group::StringEscape);
            }
        }
        "DollarQuotedText" => push(span, Group::String),
        "BlockComment" | "HashComment" | "DashComment" => push(span, Group::Comment),
        _ if SYMBOLS.contains(&terminal) => push(span, Group::Operator),
        // The `(` that ends the call's start is an operator, like the `)`
        // that closes the call.
        _ if terminal.ends_with("_CALL_OPEN") => {
            push(span, Group::Function);
            let paren = Span::new(span.right_extent - 1, span.right_extent);
            push(paren, Group::Operator);
        }
        _ if is_upper_case_name(terminal) => push(span, Group::Keyword),
        _ => {}
    }
}

/// Pushes the highlights of `node` of a parse tree. MySQL's rules use only the
/// tokens' terminals.
pub fn rules(node: ParseTree<'_>, input: &Input, highlights: &mut Vec<Highlight<Group>>) {
    if let ParseTree::Token(token) = node {
        token_rules(token, input, highlights);
    }
}

fn is_upper_case_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_uppercase())
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}
