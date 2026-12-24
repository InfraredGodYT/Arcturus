// TODO
use std::str::Chars;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    /// `--`
    LineComment {
        doc_style: Option<DocStyle>,
    },

    /// `--[[ ... ]]` or `--[=[ ... ]=]` or `--[==[ ... ]==]`
    BlockComment {
        doc_style: Option<DocStyle>,
        terminated: bool,
    },
    /// Any whitespace character sequence.
    Whitespace,

    /// An identifier.
    Ident,
    /// An identifier that is invalid because it contains emoji.
    InvalidIdent,

    /// An unknown literal prefix, like `foo#`, `foo'`, `foo"`. Excludes
    /// literal prefixes that contain emoji, which are considered "invalid".
    ///
    /// Note that only the
    /// prefix (`foo`) is included in the token, not the separator (which is
    /// lexed as its own distinct token). In Rust 2021 and later, reserved
    /// prefixes are reported as errors; in earlier editions, they result in a
    /// (allowed by default) lint, and are treated as regular identifier
    /// tokens.
    UnknownPrefix,

    /// Literals, e.g. `12u8`, `1.0e-40`, `b"123"`. Note that `_` is an invalid
    /// suffix, but may be present here on string and float literals. Users of
    /// this type will need to check for and reject that case.
    ///
    /// See [LiteralKind] for more details.
    Literal {
        kind: LiteralKind,
        suffix_start: u32,
    },

    // Integer placeholder, e.g. `12`, `0o100`, `0b120i99`, `1f32`.
    Int,

    /// Keywords in spec, e.g. `const`, `local`, `function`, `global`.

    /// Variables & Scope
    /// Constant keyword, e.g. `const` in `const x = 42`.
    Const,
    /// Variable keyword, e.g. `local` in `local x = 42`.
    Local,
    /// Function keyword, e.g. `function` in `function x() end`.
    Function,
    /// Global keyword, e.g. `global` in `global x = 42`.
    Global,

    /// Booleans
    /// True keyword, e.g. `true` in `local x = true`.
    True,
    /// False keyword, e.g. `false` in `local x = false`.
    False,
    /// And keyword, e.g. `and` in `local x = true and false`.
    And,
    /// Or keyword, e.g. `or` in `local x = true or false`.
    Or,
    /// Not keyword, e.g. `not` in `local x = not true`.
    Not,
    /// Nil keyword, e.g. `nil` in `local x = nil`.
    Nil,
    /// None keyword, e.g. `none` in `local x = none`.
    None,


    /// Control Flow
    /// If keyword, e.g. `if` in `if x then ... end`.
    If,
    /// Then keyword, e.g. `then` in `if x then ... end`.
    Then,
    /// Else keyword, e.g. `else` in `if x then ... else ... end`.
    Else,
    /// Elseif keyword, e.g. `elseif` in `if x then ... elseif y then ... end`.
    ElseIf,
    /// Return keyword, e.g. `return` in `return x`.
    Return,
    /// While keyword, e.g. `while` in `while x do ... end`.
    While,
    /// For keyword, e.g. `for` in `for x = 1, 10 do ... end`.
    For,
    /// Repeat keyword, e.g. `repeat` in `repeat ... until x`.
    Repeat,
    /// Until keyword, e.g. `until` in `repeat ... until x`.
    Until,
    /// do keyword, e.g. `do` in `for x = 1, 10 do ... end`.
    Do,
    /// end keyword, e.g. `end` in `if x then ... end`.
    End,
    /// Break keyword, e.g. `break` in `while x do ... break ... end`.
    Break,
    /// Continue keyword, e.g. `continue` in `while x do ... continue ... end`.
    Continue,
    /// in keyword, e.g. `in` in `for x in y do ... end`.
    In,
    /// Match keyword, e.g. `match` in `match x`.
    Match,
    /// When keyword, e.g. `when` in `match x case y when z then`.
    When,
    /// Case keyword, e.g. `case` in `match x case y then`.
    Case,
    /// Async keyword, e.g. `async` in `async function x() end`.
    Async,
    /// Await keyword, e.g. `await` in `local x = await y`.
    Await,

    /// Modules & Constructs

    /// Import keyword, e.g. `import` in `import x`.
    Import,
    /// Export keyword, e.g. `export` in `export x`.
    Export,
    /// Enum keyword, e.g. `enum` in `enum Color ... end`.
    Enum,
    /// Struct keyword, e.g. `struct` in `struct Point ... end`.
    Struct,
    /// Class keyword, e.g. `class` in `class Point ... end`.
    Class,
    /// Trait keyword, e.g. `trait` in `trait Drawable ... end`.
    Trait,
    /// Dyn keyword, e.g. `dyn` in `dyn Trait`.
    Dyn,
    /// Static keyword, e.g. `static` in `static x = 42`.
    Static,
    /// Public keyword, e.g. `public` in `public x = 42`.
    Public,
    /// Private keyword, e.g. `private` in `private x = 42`.
    Private,
    /// Implements keyword, e.g. `implements` in `class Point implements Drawable ... end`.
    Implements,
    /// Self keyword, e.g. `self` in `function Point:draw() ... end`.
    Self_,

    // Symbols & Operators

    /// `;`
    Semi,
    /// `,`
    Comma,
    /// `.`
    Dot,
    /// `(`
    OpenParen,
    /// `)`
    CloseParen,
    /// `{`
    OpenBrace,
    /// `}`
    CloseBrace,
    /// `[`
    OpenBracket,
    /// `]`
    CloseBracket,
    /// `@`
    At,
    /// `#`
    Pound,
    /// `~`
    Tilde,
    /// `?`
    Question,
    /// `:`
    Colon,
    /// `$`
    Dollar,
    /// `=`
    Eq,
    /// `!`
    Bang,
    /// `<`
    Lt,
    /// `>`
    Gt,
    /// `-`
    Minus,
    /// `&`
    Amp,
    /// `|`
    Pipe,
    /// `+`
    Plus,
    /// `*`
    Star,
    /// `/`
    Slash,
    /// `^`
    Caret,
    /// `%`
    Percent,

    /// Unknown token, not expected by the lexer, e.g. "№"
    Unknown,
    Eof,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Token {
    pub kind: TokenKind,
    pub start: usize, // byte offset where it begins
    pub end: usize,   // byte offset just past it
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocStyle {
    Outer,
    Inner,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LiteralKind {
    /// `12_u8`, `0o100`, `0b120i99`, `1f32`.
    Int { base: Base, empty_int: bool },
    /// `12.34f32`, `1e3`, but not `1f32`.
    Float { base: Base, empty_exponent: bool },
    /// `'a'`, `'\\'`, `'''`, `';`
    Char { terminated: bool },
    /// `"abc"`, `"abc`
    Str { terminated: bool },
    /// `b"abc"`, `b"abc`
    ByteStr { terminated: bool },
    /// `r"abc"`, `r#"abc"#`, `r####"ab"###"c"####`, `r#"a`. `None` indicates
    /// an invalid literal.
    RawStr { n_hashes: Option<u8> },
    /// `br"abc"`, `br#"abc"#`, `br####"ab"###"c"####`, `br#"a`. `None`
    /// indicates an invalid literal.
    RawByteStr { n_hashes: Option<u8> },
    /// `cr"abc"`, "cr#"abc"#", `cr#"a`. `None` indicates an invalid literal.
    RawCStr { n_hashes: Option<u8> },
}

/// Base of numeric literal encoding according to its prefix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Base {
    /// Literal starts with "0b".
    Binary = 2,
    /// Literal starts with "0o".
    Octal = 8,
    /// Literal doesn't contain a prefix.
    Decimal = 10,
    /// Literal starts with "0x".
    Hexadecimal = 16,
}

/// Walks through the source text one character at a time.
pub struct Cursor<'a> {
    source_len: usize,
    chars: Chars<'a>, // the characters not yet consumed
}

/// Returned by `first` and `second` when there is nothing left to peek at.
const EOF_CHAR: char = '\0';

impl<'a> Cursor<'a> {
    pub fn new(source: &'a str) -> Cursor<'a> {
        Cursor {
            source_len: source.len(),
            chars: source.chars(),
        }
    }

    /// The source that has not been consumed yet.
    pub fn as_str(&self) -> &'a str {
        self.chars.as_str()
    }

    /// Byte offset of the next character.
    pub fn pos(&self) -> usize {
        self.source_len - self.as_str().len()
    }

    pub fn is_eof(&self) -> bool {
        self.as_str().is_empty()
    }

    /// Peeks at the next character without consuming it.
    pub fn first(&self) -> char {
        self.chars.clone().next().unwrap_or(EOF_CHAR)
    }

    /// Peeks at the character after that.
    pub fn second(&self) -> char {
        let mut iter = self.chars.clone();
        iter.next();
        iter.next().unwrap_or(EOF_CHAR)
    }

    /// Consumes the next character.
    pub fn bump(&mut self) -> Option<char> {
        self.chars.next()
    }

    /// Consumes characters for as long as `predicate` is true.
    pub fn eat_while(&mut self, predicate: impl Fn(char) -> bool) {
        while !self.is_eof() && predicate(self.first()) {
            self.bump();
        }
    }

    /// Reads one token.
    pub fn advance_token(&mut self) -> Token {
        let start = self.pos();
        let rest = self.as_str();   // new: begins with the token we're about to read

        let Some(first_char) = self.bump() else {
            return Token {
                kind: TokenKind::Eof,
                start,
                end: start,
            };
        };

        let kind = match first_char {
            ' ' | '\t' | '\r' | '\n' => {
                self.eat_while(|c| matches!(c, ' ' | '\t' | '\r' | '\n'));
                TokenKind::Whitespace
            }

            // One-character tokens.
            ';' => TokenKind::Semi,
            ',' => TokenKind::Comma,
            '.' => TokenKind::Dot,
            '(' => TokenKind::OpenParen,
            ')' => TokenKind::CloseParen,
            '{' => TokenKind::OpenBrace,
            '}' => TokenKind::CloseBrace,
            '[' => TokenKind::OpenBracket,
            ']' => TokenKind::CloseBracket,
            '@' => TokenKind::At,
            '#' => TokenKind::Pound,
            '~' => TokenKind::Tilde,
            '?' => TokenKind::Question,
            ':' => TokenKind::Colon,
            '=' => TokenKind::Eq,
            '!' => TokenKind::Bang,
            '<' => TokenKind::Lt,
            '>' => TokenKind::Gt,
            '-' => TokenKind::Minus,
            '&' => TokenKind::Amp,
            '|' => TokenKind::Pipe,
            '+' => TokenKind::Plus,
            '*' => TokenKind::Star,
            '/' => TokenKind::Slash,
            '^' => TokenKind::Caret,
            '%' => TokenKind::Percent,

            c if c.is_ascii_alphabetic() || c == '_' => {
                self.eat_while(|c| c.is_ascii_alphanumeric() || c == '_');
                let word = &rest[..self.pos() - start];
                match word {
                    "const" => TokenKind::Const,
                    "local" => TokenKind::Local,
                    "global" => TokenKind::Global,
                    "function" => TokenKind::Function,
                    "async" => TokenKind::Async,
                    "await" => TokenKind::Await,
                    "import" => TokenKind::Import,
                    "export" => TokenKind::Export,
                    "struct" => TokenKind::Struct,
                    "class" => TokenKind::Class,
                    "trait" => TokenKind::Trait,
                    "dyn" => TokenKind::Dyn,
                    "static" => TokenKind::Static,
                    "public" => TokenKind::Public,
                    "private" => TokenKind::Private,
                    "implements" => TokenKind::Implements,
                    "self" => TokenKind::Self_,
                    _ => TokenKind::Ident,
                }
            },

            '0'..='9' => {
                self.eat_while(|c| c.is_ascii_digit());
                TokenKind::Int
            },

            // Words, numbers, strings and comments are still to be written.
            _ => TokenKind::Unknown,
        };

        Token {
            kind,
            start,
            end: self.pos(),
        }
    }
}

pub fn lex(source: &str) -> Vec<Token> {
    let mut cursor = Cursor::new(source);
    let mut tokens = Vec::new();

    loop {
        let token = cursor.advance_token();
        if token.kind != TokenKind::Whitespace {
            tokens.push(token);
        }
        if token.kind == TokenKind::Eof {
            return tokens;
        }
    }
}

#[cfg(test)] // only compiled when testing
mod tests {
    use super::*;

    #[test]
    // Test that the lexer correctly identifies tokens in a simple input string.
    fn test_lex_simple() {
        let source = "const x = 42";
        let tokens = lex(source);

        println!("{:?}", tokens); // Print the tokens for debugging

        assert_eq!(tokens.len(), 5); // 'const', 'x', '=', '42', EOF
        assert_eq!(tokens[0].kind, TokenKind::Const); // 'const'
        assert_eq!(tokens[1].kind, TokenKind::Ident); // 'x'
        assert_eq!(tokens[2].kind, TokenKind::Eq); // '='
        assert_eq!(tokens[3].kind, TokenKind::Int); // '42'
        assert_eq!(tokens[4].kind, TokenKind::Eof); // EOF
    }

    #[test]
    fn test_lex_local_variable() {
        let source = "local y = 7";
        let tokens = lex(source);

        println!("{:?}", tokens); // Print the tokens for debugging

        assert_eq!(tokens.len(), 5); // 'local', 'y', '=', '7', EOF
        assert_eq!(tokens[0].kind, TokenKind::Local); // 'local'
        assert_eq!(tokens[1].kind, TokenKind::Ident); // 'y'
        assert_eq!(tokens[2].kind, TokenKind::Eq); // '='
        assert_eq!(tokens[3].kind, TokenKind::Int); // '7'
        assert_eq!(tokens[4].kind, TokenKind::Eof); // EOF
    }
}