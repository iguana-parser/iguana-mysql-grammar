//! The highlighting rules of MySQL (`iguana_runtime::highlight`). The
//! generated `lib.rs` declares this file as the module `highlighting`.

use iguana_runtime::{
    highlight::{Highlight, HighlightGroup, backslash_escapes},
    input::{Input, Span},
};

use crate::parse_tree::{ParseTree, Token};

/// The highlight groups of MySQL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Keyword,
    Operator,
    Comment,
    Number,
    String,
    StringEscape,
    Function,
}

impl HighlightGroup for Group {
    fn name(self) -> &'static str {
        match self {
            Group::Keyword => "keyword",
            Group::Operator => "operator",
            Group::Comment => "comment",
            Group::Number => "number",
            Group::String => "string",
            Group::StringEscape => "string.escape",
            Group::Function => "function",
        }
    }
}

/// Pushes the highlights of `token` from its terminal alone, for
/// `lexical_highlight` and for each token in `rules`.
///
/// A keyword is a literal of a syntax rule that contains a letter, such as
/// `"select"`. Because the grammar has `@IgnoreCase`, such a literal is
/// case-insensitive, and the name of its terminal is `i"select"`. A keyword
/// that is a lexical rule, such as `Any = "any" | "some"`, is in
/// `KEYWORD_RULES`. In the scan, a name that is also a keyword, such as `name`
/// or `status`, is a keyword.
///
/// The start of a built-in function call is a literal with the name and the
/// `(`, such as `"count("`. The name is a function, and the `(` is an
/// operator, like the `)` that closes the call.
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
        // The literals of the syntax rules are the operators and the
        // punctuation, such as `"+"` and `"("`. The name of a literal's
        // terminal is the literal with its quotes.
        _ if terminal.starts_with('"') => push(span, Group::Operator),
        // These two operators are lexical rules, like the keywords in
        // `KEYWORD_RULES`.
        "AtAtSign" | "NotEqual" => push(span, Group::Operator),
        _ if terminal.starts_with("i\"") && terminal.ends_with("(\"") => {
            let paren = Span::new(span.right_extent - 1, span.right_extent);
            push(
                Span::new(span.left_extent, paren.left_extent),
                Group::Function,
            );
            push(paren, Group::Operator);
        }
        _ if terminal.starts_with("i\"") || KEYWORD_RULES.contains(&terminal) => {
            push(span, Group::Keyword)
        }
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

/// The lexical rules of `mysql.iggy` that are keywords. Each is a keyword
/// with several spellings, such as `Any = "any" | "some"`, except `Into` and
/// `Key`, which have one spelling and are operands of `!>>>`.
const KEYWORD_RULES: &[&str] = &[
    "Any",
    "BigInt",
    "Char",
    "Columns",
    "CurrentTimestamp",
    "Database",
    "Databases",
    "Day",
    "Decimal",
    "Distinct",
    "Double",
    "Float",
    "GeometryCollection",
    "Hour",
    "Int",
    "Into",
    "Key",
    "MediumInt",
    "Minute",
    "Month",
    "Quarter",
    "Regexp",
    "RelayThread",
    "Second",
    "SmallInt",
    "TinyInt",
    "VarChar",
    "Week",
    "Year",
];

#[cfg(test)]
mod tests {
    use iguana_runtime::{arena::Arena, highlight::lexical_highlight};

    use super::*;
    use crate::scanner::MySqlScanner;

    /// The text of each highlight of `group` in the scan of `text`.
    fn scanned(text: &str, group: Group) -> Vec<String> {
        let input = Input::from(text);
        let arena = Arena::new();
        let mut scanner = MySqlScanner::new(&input, &arena);
        lexical_highlight(&mut scanner, &input, Token::new, token_rules)
            .into_iter()
            .filter(|highlight| highlight.group == group)
            .map(|highlight| input.text(highlight.span))
            .collect()
    }

    #[test]
    fn a_built_in_function_call_is_a_function_in_the_scan() {
        // The input is not valid, and its highlights come from the scan.
        assert_eq!(
            scanned("SELECT COUNT(*), NOW(), MAX(x), SUM(x) +", Group::Function),
            ["COUNT", "NOW", "MAX", "SUM"]
        );
        assert_eq!(
            scanned("select substr(a, 1) +", Group::Function),
            ["substr"]
        );
    }

    #[test]
    fn a_function_name_without_a_call_is_not_a_function_in_the_scan() {
        assert!(scanned("SELECT count, max FROM t +", Group::Function).is_empty());
        // MySQL takes the name as a built-in function only if the `(` comes
        // directly after it.
        assert!(scanned("SELECT count (*) +", Group::Function).is_empty());
    }

    #[test]
    fn a_literal_of_a_syntax_rule_is_an_operator() {
        assert_eq!(
            scanned("SELECT (a) FROM {t} : +", Group::Operator),
            ["(", ")", "{", "}", ":", "+"]
        );
    }

    #[test]
    fn a_case_insensitive_literal_and_a_rule_of_literals_are_keywords() {
        // `Distinct` is the rule `"distinct" | "distinctrow"`.
        assert_eq!(
            scanned("select Distinct a FROM t WHERE +", Group::Keyword),
            ["select", "Distinct", "FROM", "WHERE"]
        );
    }

    #[test]
    fn a_lexical_rule_of_an_operator_is_an_operator() {
        assert_eq!(
            scanned("@@x != 1 <> +", Group::Operator),
            ["@@", "!=", "<>", "+"]
        );
    }

    #[test]
    fn the_paren_of_a_built_in_function_call_is_an_operator() {
        assert_eq!(
            scanned("SELECT COUNT(x) +", Group::Operator),
            ["(", ")", "+"]
        );
    }
}
