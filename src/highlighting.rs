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

/// Pushes the highlights of `token` from its terminal alone, for
/// `lexical_highlight` and for each token in `rules`.
///
/// A keyword is a literal of a syntax rule that contains a letter, such as
/// `"select"`. Because the grammar has `@IgnoreCase`, such a literal is
/// case-insensitive, and the name of its terminal is `i"select"`. A keyword
/// with several spellings is a lexical rule with a name in upper case, such
/// as `ANY = "any" | "some"`. In the scan, a name that is also a keyword, such
/// as `name` or `status`, is a keyword.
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
        // These two operators are lexical rules with names in upper case,
        // like the keywords with several spellings.
        "AT_AT_SIGN" | "NOT_EQUAL" => push(span, Group::Operator),
        _ if terminal.starts_with("i\"") && terminal.ends_with("(\"") => {
            let paren = Span::new(span.right_extent - 1, span.right_extent);
            push(
                Span::new(span.left_extent, paren.left_extent),
                Group::Function,
            );
            push(paren, Group::Operator);
        }
        _ if terminal.starts_with("i\"") || is_upper_case_name(terminal) => {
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

fn is_upper_case_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_uppercase())
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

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
        // `DISTINCT` is the rule `"distinct" | "distinctrow"`.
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
