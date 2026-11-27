<h1 align="center">MySQL grammar for Iguana</h1>

A MySQL grammar for
[Iguana](https://github.com/iguana-parser/iguana-rs), written in
[Iggy](https://iguana-parser.org/docs/grammar-definition/).
The grammar is defined in [`mysql.iggy`](mysql.iggy), with syntax and
interpretations checked against Oracle's
[MySQL Reference Manual](https://dev.mysql.com/doc/refman/9.7/en/) and the
[MySQL 9.7.4 parser](https://github.com/mysql/mysql-server/blob/mysql-9.7.4/sql/sql_yacc.yy).

The grammar has three notable design choices:

- **Expressions** use natural recursive rules. Precedence and associativity
  select the intended tree without splitting expressions into a hierarchy of
  nonterminals. Set operations use the same approach. The
  [disambiguation documentation](https://iguana-parser.org/docs/grammar-definition/disambiguation/)
  explains the notation.
- **Layout** handles whitespace and MySQL's block, hash and dash comments.
  Follow restrictions prevent layout from stopping while another whitespace
  or comment token remains. See the
  [layout documentation](https://iguana-parser.org/docs/grammar-definition/layout/).
- **Contextual keywords** and function names are recognized according to their
  position. Lexical restrictions handle keyword boundaries and distinguish
  identifiers from function calls. The
  [single-phase parsing documentation](https://iguana-parser.org/docs/concepts/single-phase-parsing/)
  explains how token matching follows the grammar context.

## Scope

The grammar targets MySQL 9.7.4 LTS with default SQL syntax modes. Double quotes
delimit strings and backticks delimit identifiers; `SET sql_mode` does not
change the parsing mode. Start symbols are `Queries` for scripts,
`SimpleStatement` for a statement, and `Expression` for an expression.

It follows MySQL syntax within this profile, but is not an exact conformance
validator. Some known differences are listed in
[Differences from MySQL](#differences-from-mysql).
Executable comments and client commands such as `DELIMITER` require separate
handling. Server semantic validation is outside the grammar's scope.

## Differences from MySQL

The grammar differs from the reference manual and the MySQL 9.7.4 parser in
several cases, including the following. In each case below, some inputs that are
not valid in MySQL are valid in the grammar.

- **`INTO` placements.** Some context-dependent restrictions on `INTO` are not
  part of the grammar.
- **Subqueries in `PURGE ... BEFORE`.** A subquery is valid there.
- **Quoted option values.** A few options can have quoted values that are not
  valid in MySQL.
- **NUL in backtick identifiers.** A backtick identifier can contain a NUL
  character.
- **Function names followed directly by `(`.** A built-in function name such
  as `count` is a valid identifier even when `(` directly follows it, as in
  `CREATE TABLE count(i INT)`. MySQL's lexer reads `count(` as the function
  keyword, which is not an identifier. With a space, as in
  `CREATE TABLE count (i INT)`, the input is valid in both.

## Keywords

A keyword is either a literal in a syntax rule, such as `"select"`, or a
lexical rule. The choice follows the tokens of MySQL's lexer, defined in
[`sql/lex.h`](https://github.com/mysql/mysql-server/blob/mysql-9.7.4/sql/lex.h):

- **Spellings of one MySQL token** are one lexical rule. In MySQL, `SECOND`
  and `SQL_TSI_SECOND` are both `SECOND_SYM`, and the grammar has
  `Second = "second" | "sql_tsi_second"`. MySQL's parser does not distinguish
  the two spellings. The parse tree has the same leaf, `Second`, for both.
- **Different MySQL tokens** are separate literals in a syntax rule. In MySQL,
  `DISK`, `MEMORY`, and `DEFAULT` are `DISK_SYM`, `MEMORY_SYM`, and
  `DEFAULT_SYM`, and the grammar has `StorageMedia = "disk" | "memory" | "default"`.
  Each word is its own leaf in the parse tree, and each alternative becomes a
  variant of the generated `StorageMedia` type.

The highlighting rules color a lexical rule as a keyword only if the rule is
listed in `KEYWORD_RULES` in [`src/highlighting.rs`](src/highlighting.rs).

## Build and tests

The Rust sources under `src/` are generated from [`mysql.iggy`](mysql.iggy)
with Iguana `0.1.0-alpha.5`, the version `Cargo.toml` pins, and should not be
edited directly. After changing the grammar, regenerate the parser with the
same Iguana version and rebuild it:

```sh
iguana generate
cargo build
```

Generation uses default settings, including match memoization. Add
`--first-parse true` to generate the first-parse version with the other
settings unchanged.

The repository has golden-file tests for individual language features,
including expected parse trees and rejected inputs:

```sh
target/debug/iguana-mysql --dir tests/queries --ext sql --start Queries --check-sexpr
target/debug/iguana-mysql --dir tests/expressions --ext sql --start Expression --check-sexpr
target/debug/iguana-mysql --dir tests/query-expression-parens --ext sql --start QueryExpressionParens --check-sexpr
(
  for start in Identifier LabelIdentifier RoleIdentifier LValueIdentifier UnquotedIdentifier UnqualifiedFunctionName; do
    target/debug/iguana-mysql --dir "tests/keyword-contexts/$start" --ext sql --start "$start" --check-sexpr || exit 1
  done
)
```

`tests/keyword-contexts` checks one fixed word from each of the eight classes
directly against these rules, plus ordinary and backticked controls. Rejected
inputs are separate files so one error cannot hide later cases. Query tests
also cover the same classes in `SET ROLE` and `GRANT` statements (where
privilege alternatives can accept words rejected as role identifiers), and the
adjacent-parenthesis distinction between the built-in call `COUNT(a)` and the
generic call `COUNT (a)`.

The default corpus is listed in [`corpus/repos.txt`](corpus/repos.txt).
See [`corpus/README.md`](corpus/README.md) for the current cached-file scope.
Run the benchmark with a release build:

```sh
cargo build --release --bin iguana-mysql
target/release/iguana-mysql --benchmark
```

See [Developing grammars](https://iguana-parser.org/grammars/) for Iguana's
grammar and test workflow.
