// TODO
use std::str::Chars;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    /// `--`
    LineComment,

    /// `--[[ ... ]]` or `--[=[ ... ]=]` or `--[==[ ... ]==]`
    BlockComment {
        terminated: bool
    },
    /// Any whitespace character sequence.
    Whitespace,

    /// An identifier.
    Ident,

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
    /// As keyword, e.g. `as` in `local x = y as z`.
    As,
    /// Is keyword, e.g. `is` in `local x = y is z`.
    Is,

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
    /// Trait Self
    TraitSelf,

    // Symbols & Operators
    /// `;`
    Semi,
    /// `,`
    Comma,
    /// `.`
    Dot,
    /// `..`
    DoubleDot,
    /// `...`
    TripleDot,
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
    /// `//`
    DoubleSlash,
    /// `==`
    DoubleEq,
    /// `??`
    DoubleQuestion,
    /// `?.`
    QuestionDot,
    /// `?:`
    QuestionColon,
    /// `=>`
    FatArrow,
    /// `->`
    TypeArrow,

    /// Compound operators, e.g. `+=`, `-=`, `*=`, `/=`, `%=`, `^=`.
    /// Note that `=` is not included here, as it is a separate token.

    /// +=
    PlusEq,
    /// -=
    MinusEq,
    /// *=
    MulEq,
    /// /=
    DivEq,
    /// %=
    ModEq,
    /// ^=
    ExpEq,
    /// `//=`
    FloorDivEq,
    /// `..=`
    ConcatEq,
    /// `??=`
    CoalesceEq,
    /// `!=`
    NotEq,
    /// `>=`
    GtEq,
    /// `<=`
    LtEq,

    /// Bitwise operators, e.g. `&`, `|`, `<<`, `>>`.
    /// Unary `~` is BitNot, binary `~` is BitXor, and `^` is Pow.

    /// `<<`
    ShiftLeft,
    /// `>>`
    ShiftRight,
    /// `&`
    BitAnd,
    /// `|`
    BitOr,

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

    /// Called just after `--` has been consumed.
    fn comment(&mut self) -> TokenKind {
        if self.first() == '[' {
            self.bump();

            let before = self.pos();
            self.eat_while(|c| c == '=');
            let level = self.pos() - before; // how many `=` there were

            if self.first() == '[' {
                self.bump();
                let close = format!("]{}]", "=".repeat(level));   // here

                while !self.is_eof() && !self.as_str().starts_with(&close) {
                    self.bump();
                }
                if self.as_str().starts_with(&close) {
                    for _ in 0..close.len() {
                        self.bump();
                    }
                    return TokenKind::BlockComment {terminated: true};
                } else {
                    return TokenKind::BlockComment {terminated: false};
                }

            }
        }

        // Everything else is a line comment.
        self.eat_while(|c| c != '\n');
        TokenKind::LineComment
    }

    /// Reads one token.
    pub fn advance_token(&mut self) -> Token {
        let start = self.pos();
        let rest = self.as_str(); // new: begins with the token we're about to read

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
            '(' => TokenKind::OpenParen,
            ')' => TokenKind::CloseParen,
            '{' => TokenKind::OpenBrace,
            '}' => TokenKind::CloseBrace,
            '[' => TokenKind::OpenBracket,
            ']' => TokenKind::CloseBracket,
            '@' => TokenKind::At,
            '#' => TokenKind::Pound,
            '~' => TokenKind::Tilde,
            ':' => TokenKind::Colon,
            '&' => TokenKind::BitAnd,
            '|' => TokenKind::BitOr,

            // Two/Three character tokens
            '*' => match self.first() {
                '=' => {
                    self.bump();
                    TokenKind::MulEq
                }
                _ => TokenKind::Star,
            },
            '-' => match self.first() {
                '=' => {
                    self.bump();
                    TokenKind::MinusEq
                }
                '-' => {
                    self.bump();
                    self.comment()
                }
                '>' => {
                    self.bump();
                    TokenKind::TypeArrow
                }
                _ => TokenKind::Minus,
            },
            '+' => match self.first() {
                '=' => {
                    self.bump();
                    TokenKind::PlusEq
                }
                _ => TokenKind::Plus,
            },
            '^' => match self.first() {
                '=' => {
                    self.bump();
                    TokenKind::ExpEq
                }
                _ => TokenKind::Caret,
            },
            '%' => match self.first() {
                '=' => {
                    self.bump();
                    TokenKind::ModEq
                }
                _ => TokenKind::Percent,
            },
            '/' => match self.first() {
                '/' => {
                    self.bump(); // now we have `//`
                    if self.first() == '=' {
                        self.bump();
                        TokenKind::FloorDivEq
                    } else {
                        TokenKind::DoubleSlash
                    }
                }
                '=' => {
                    self.bump();
                    TokenKind::DivEq
                }
                _ => TokenKind::Slash,
            },
            '.' => match self.first() {
                '.' => {
                    self.bump();
                    if self.first() == '=' {
                        self.bump();
                        TokenKind::ConcatEq
                    } else if self.first() == '.' {
                        self.bump();
                        TokenKind::TripleDot
                    } else {
                        TokenKind::DoubleDot
                    }
                }
                _ => TokenKind::Dot,
            },
            '?' => match self.first() {
                '?' => {
                    self.bump();
                    if self.first() == '=' {
                        self.bump();
                        TokenKind::CoalesceEq
                    } else {
                        TokenKind::DoubleQuestion
                    }
                }
                '.' => {
                    self.bump();
                    TokenKind::QuestionDot
                },
                ':' => {
                    self.bump();
                    TokenKind::QuestionColon
                }
                _ => TokenKind::Question,
            },
            '>' => match self.first() {
                '>' => {
                    self.bump();
                    TokenKind::ShiftRight
                }
                '=' => {
                    self.bump();
                    TokenKind::GtEq
                }
                _ => TokenKind::Gt,
            },
            '<' => match self.first() {
                '<' => {
                    self.bump();
                    TokenKind::ShiftLeft
                }
                '=' => {
                    self.bump();
                    TokenKind::LtEq
                }
                _ => TokenKind::Lt,
            },
            '=' => match self.first() {
                '=' => {
                    self.bump();
                    TokenKind::DoubleEq
                }
                '>' => {
                    self.bump();
                    TokenKind::FatArrow
                }
                _ => TokenKind::Eq,
            },
            '!' => match self.first() {
                '=' => {
                    self.bump();
                    TokenKind::NotEq
                }
                _ => TokenKind::Bang,
            },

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
                    "Self" => TokenKind::TraitSelf,
                    "true" => TokenKind::True,
                    "false" => TokenKind::False,
                    "and" => TokenKind::And,
                    "or" => TokenKind::Or,
                    "not" => TokenKind::Not,
                    "nil" => TokenKind::Nil,
                    "none" => TokenKind::None,
                    "if" => TokenKind::If,
                    "then" => TokenKind::Then,
                    "else" => TokenKind::Else,
                    "elseif" => TokenKind::ElseIf,
                    "return" => TokenKind::Return,
                    "while" => TokenKind::While,
                    "for" => TokenKind::For,
                    "repeat" => TokenKind::Repeat,
                    "until" => TokenKind::Until,
                    "do" => TokenKind::Do,
                    "end" => TokenKind::End,
                    "break" => TokenKind::Break,
                    "continue" => TokenKind::Continue,
                    "in" => TokenKind::In,
                    "as" => TokenKind::As,
                    "is" => TokenKind::Is,
                    "match" => TokenKind::Match,
                    "when" => TokenKind::When,
                    "case" => TokenKind::Case,
                    "enum" => TokenKind::Enum,

                    _ => TokenKind::Ident,
                }
            }

            '0'..='9' => {
                self.eat_while(|c| c.is_ascii_digit());
                TokenKind::Int
            }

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
        if !matches!(token.kind, TokenKind::Whitespace | TokenKind::LineComment | TokenKind::BlockComment{terminated: true}) {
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
    
    fn kinds(source: &str) -> Vec<TokenKind> {
        lex(source).into_iter().map(|t| t.kind).collect()
    }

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

    #[test]
    fn test_lex_operators() {
        let source = "
        local z = 7 + 5
        z //= 4
        ";
        let tokens = lex(source);

        println!("{:?}", tokens); // Print the tokens for debugging

        assert_eq!(tokens.len(), 10); // Include EOF
        assert_eq!(tokens[0].kind, TokenKind::Local); // 'local'
        assert_eq!(tokens[1].kind, TokenKind::Ident); // 'z'
        assert_eq!(tokens[2].kind, TokenKind::Eq); // '='
        assert_eq!(tokens[3].kind, TokenKind::Int); // '7'
        assert_eq!(tokens[4].kind, TokenKind::Plus); // '+'
        assert_eq!(tokens[5].kind, TokenKind::Int); // '5'
        assert_eq!(tokens[6].kind, TokenKind::Ident); // 'z'
        assert_eq!(tokens[7].kind, TokenKind::FloorDivEq); // '//='
        assert_eq!(tokens[8].kind, TokenKind::Int); // '4'
        assert_eq!(tokens[9].kind, TokenKind::Eof); // EOF
    }

    #[test]
    fn lexes_comparisons() {
        use TokenKind::*;
        assert_eq!(kinds("== != <= >="), vec![DoubleEq, NotEq, LtEq, GtEq, Eof]);
        assert_eq!(kinds("?. ?: ?? ??="), vec![QuestionDot, QuestionColon, DoubleQuestion, CoalesceEq, Eof]);
        assert_eq!(kinds("1 -- add one\n2"), vec![Int, Int, Eof]);
        assert_eq!(kinds("1 -- last line"), vec![Int, Eof]);
    }

    #[test]
    fn lexes_block_comments() {
        use TokenKind::*;
        assert_eq!(kinds("1 --[[ a\nb ]] 2"), vec![Int, Int, Eof]);
        assert_eq!(kinds("1 --[==[ ]] still inside ]==] 2"), vec![Int, Int, Eof]);
        assert_eq!(kinds("1 --[not a block\n2"), vec![Int, Int, Eof]);
        assert_eq!(kinds("1 --[[ oops"), vec![Int, BlockComment { terminated: false }, Eof]);
    }
}
