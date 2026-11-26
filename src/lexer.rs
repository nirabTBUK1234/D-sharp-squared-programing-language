use std::iter::Peekable;
use std::str::Chars;

use crate::error::Error;

#[derive(Clone, Debug, PartialEq)]
pub enum TokenKind {
    // punctuation
    LeftBrace,
    RightBrace,
    LeftParen,
    RightParen,
    LeftBracket,
    RightBracket,
    Comma,
    Colon,
    Semicolon,
    Newline,
    Dot,
    DotDot,
    DotDotEqual,
    Dollar,

    // operators
    Plus,
    Minus,
    Star,
    StarStar,
    Slash,
    Percent,
    Assign,
    Equal,
    NotEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,
    Arrow,
    And,
    Or,
    Not,

    // keywords
    Def,
    Del,
    If,
    Elif,
    Else,
    While,
    Loop,
    For,
    In,
    Break,
    Continue,
    Return,
    True,
    False,
    None,
    Matrix,
    Struct,
    Impl,
    Trait,
    Macro,
    Import,
    Test,
    Try,
    Except,
    Finally,
    Raise,
    As,
    Lambda,

    // literals
    Identifier(String),
    Int(i64),
    Float(f64),
    Text(String),

    Eof,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
}

pub fn lex(source: &str) -> Result<Vec<Token>, Error> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut chars = source.chars().peekable();
    let mut line = 1usize;

    while let Some(&ch) = chars.peek() {
        let token_line = line;

        match ch {
            ' ' | '\t' | '\r' => {
                chars.next();
            }
            '\n' => {
                chars.next();
                tokens.push(Token {
                    kind: TokenKind::Newline,
                    line,
                });
                line += 1;
            }
            // Python-style comment: everything to the end of the line.
            '#' => {
                while let Some(&c) = chars.peek() {
                    if c == '\n' {
                        break;
                    }
                    chars.next();
                }
            }
            '{' => single(&mut chars, &mut tokens, TokenKind::LeftBrace, token_line),
            '}' => single(&mut chars, &mut tokens, TokenKind::RightBrace, token_line),
            '(' => single(&mut chars, &mut tokens, TokenKind::LeftParen, token_line),
            ')' => single(&mut chars, &mut tokens, TokenKind::RightParen, token_line),
            '[' => single(&mut chars, &mut tokens, TokenKind::LeftBracket, token_line),
            ']' => single(&mut chars, &mut tokens, TokenKind::RightBracket, token_line),
            ',' => single(&mut chars, &mut tokens, TokenKind::Comma, token_line),
            ':' => single(&mut chars, &mut tokens, TokenKind::Colon, token_line),
            ';' => single(&mut chars, &mut tokens, TokenKind::Semicolon, token_line),
            '.' => {
                chars.next();
                let kind = if chars.peek() == Some(&'.') {
                    chars.next();
                    if chars.peek() == Some(&'=') {
                        chars.next();
                        TokenKind::DotDotEqual
                    } else {
                        TokenKind::DotDot
                    }
                } else {
                    TokenKind::Dot
                };
                tokens.push(Token {
                    kind,
                    line: token_line,
                });
            }
            '$' => single(&mut chars, &mut tokens, TokenKind::Dollar, token_line),
            '+' => single(&mut chars, &mut tokens, TokenKind::Plus, token_line),
            '-' => {
                chars.next();
                if chars.peek() == Some(&'>') {
                    chars.next();
                    tokens.push(Token {
                        kind: TokenKind::Arrow,
                        line: token_line,
                    });
                } else {
                    tokens.push(Token {
                        kind: TokenKind::Minus,
                        line: token_line,
                    });
                }
            }
            '*' => {
                chars.next();
                let kind = if chars.peek() == Some(&'*') {
                    chars.next();
                    TokenKind::StarStar
                } else {
                    TokenKind::Star
                };
                tokens.push(Token {
                    kind,
                    line: token_line,
                });
            }
            '/' => single(&mut chars, &mut tokens, TokenKind::Slash, token_line),
            '%' => single(&mut chars, &mut tokens, TokenKind::Percent, token_line),
            '=' => {
                chars.next();
                let kind = match chars.peek() {
                    Some('=') => {
                        chars.next();
                        TokenKind::Equal
                    }
                    Some('<') => {
                        chars.next();
                        TokenKind::LessEqual
                    }
                    Some('>') => {
                        chars.next();
                        TokenKind::GreaterEqual
                    }
                    _ => TokenKind::Assign,
                };
                tokens.push(Token {
                    kind,
                    line: token_line,
                });
            }
            '!' => {
                chars.next();
                let kind = if chars.peek() == Some(&'=') {
                    chars.next();
                    TokenKind::NotEqual
                } else {
                    TokenKind::Not
                };
                tokens.push(Token {
                    kind,
                    line: token_line,
                });
            }
            '>' => {
                chars.next();
                let kind = if chars.peek() == Some(&'=') {
                    chars.next();
                    TokenKind::GreaterEqual
                } else {
                    TokenKind::Greater
                };
                tokens.push(Token {
                    kind,
                    line: token_line,
                });
            }
            '<' => {
                chars.next();
                let kind = if chars.peek() == Some(&'=') {
                    chars.next();
                    TokenKind::LessEqual
                } else {
                    TokenKind::Less
                };
                tokens.push(Token {
                    kind,
                    line: token_line,
                });
            }
            '&' => {
                chars.next();
                if chars.peek() == Some(&'&') {
                    chars.next();
                    tokens.push(Token {
                        kind: TokenKind::And,
                        line: token_line,
                    });
                } else {
                    return Err(Error::new(token_line, "use '&&' or 'and' for and"));
                }
            }
            '|' => {
                chars.next();
                if chars.peek() == Some(&'|') {
                    chars.next();
                    tokens.push(Token {
                        kind: TokenKind::Or,
                        line: token_line,
                    });
                } else {
                    return Err(Error::new(token_line, "use '||' or 'or' for or"));
                }
            }
            '0'..='9' => {
                let kind = number(&mut chars, token_line)?;
                tokens.push(Token {
                    kind,
                    line: token_line,
                });
            }
            '"' | '\'' => {
                let kind = text(&mut chars, &mut line)?;
                tokens.push(Token {
                    kind,
                    line: token_line,
                });
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let word = identifier(&mut chars);
                tokens.push(Token {
                    kind: keyword(&word),
                    line: token_line,
                });
            }
            other => {
                return Err(Error::new(
                    token_line,
                    format!("unexpected character '{other}'"),
                ));
            }
        }
    }

    tokens.push(Token {
        kind: TokenKind::Eof,
        line,
    });
    Ok(tokens)
}

fn single(
    chars: &mut Peekable<Chars<'_>>,
    tokens: &mut Vec<Token>,
    kind: TokenKind,
    line: usize,
) {
    chars.next();
    tokens.push(Token { kind, line });
}

fn identifier(chars: &mut Peekable<Chars<'_>>) -> String {
    let mut word = String::new();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_alphanumeric() || c == '_' {
            word.push(c);
            chars.next();
        } else {
            break;
        }
    }
    word
}

fn keyword(word: &str) -> TokenKind {
    match word {
        "def" => TokenKind::Def,
        "del" => TokenKind::Del,
        "if" => TokenKind::If,
        "elif" => TokenKind::Elif,
        "else" => TokenKind::Else,
        "while" => TokenKind::While,
        "loop" => TokenKind::Loop,
        "for" => TokenKind::For,
        "in" => TokenKind::In,
        "break" => TokenKind::Break,
        "continue" => TokenKind::Continue,
        "return" => TokenKind::Return,
        "True" | "true" => TokenKind::True,
        "False" | "false" => TokenKind::False,
        "None" | "none" => TokenKind::None,
        "matrix" | "mat" | "matrex" => TokenKind::Matrix,
        "struct" => TokenKind::Struct,
        "impl" => TokenKind::Impl,
        "trait" => TokenKind::Trait,
        "macro" => TokenKind::Macro,
        "import" => TokenKind::Import,
        "test" => TokenKind::Test,
        "try" => TokenKind::Try,
        "except" => TokenKind::Except,
        "finally" => TokenKind::Finally,
        "raise" => TokenKind::Raise,
        "as" => TokenKind::As,
        "lambda" => TokenKind::Lambda,
        "and" => TokenKind::And,
        "or" => TokenKind::Or,
        "not" => TokenKind::Not,
        _ => TokenKind::Identifier(word.to_string()),
    }
}

fn number(chars: &mut Peekable<Chars<'_>>, line: usize) -> Result<TokenKind, Error> {
    let mut text = String::new();

    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() {
            text.push(c);
            chars.next();
        } else {
            break;
        }
    }

    let mut is_float = false;
    // `1..5` is a range, not the float `1.` followed by `.5`, so only consume
    // the dot when a digit follows it.
    let starts_float = chars.peek() == Some(&'.') && {
        let mut lookahead = chars.clone();
        lookahead.next();
        lookahead.peek().is_some_and(|c| c.is_ascii_digit())
    };
    if starts_float {
        chars.next();
        is_float = true;
        text.push('.');

        let mut digits = 0;
        while let Some(&c) = chars.peek() {
            if c.is_ascii_digit() {
                text.push(c);
                chars.next();
                digits += 1;
            } else {
                break;
            }
        }

        if digits == 0 {
            return Err(Error::new(line, format!("invalid number '{text}'")));
        }
    }

    if is_float {
        text.parse::<f64>()
            .map(TokenKind::Float)
            .map_err(|_| Error::new(line, format!("invalid number '{text}'")))
    } else {
        text.parse::<i64>()
            .map(TokenKind::Int)
            .map_err(|_| Error::new(line, format!("number is too large: {text}")))
    }
}

fn text(chars: &mut Peekable<Chars<'_>>, line: &mut usize) -> Result<TokenKind, Error> {
    let quote = chars.next().unwrap_or('"');
    let mut text = String::new();

    loop {
        match chars.next() {
            None => return Err(Error::new(*line, "unterminated text literal")),
            Some('\n') => {
                *line += 1;
                text.push('\n');
            }
            Some('\\') => match chars.next() {
                Some('n') => text.push('\n'),
                Some('t') => text.push('\t'),
                Some('r') => text.push('\r'),
                Some('\\') => text.push('\\'),
                Some('"') => text.push('"'),
                Some('\'') => text.push('\''),
                Some(other) => {
                    text.push('\\');
                    text.push(other);
                }
                None => return Err(Error::new(*line, "unterminated text literal")),
            },
            Some(c) if c == quote => break,
            Some(c) => text.push(c),
        }
    }

    Ok(TokenKind::Text(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str) -> Vec<TokenKind> {
        lex(source)
            .unwrap()
            .into_iter()
            .map(|token| token.kind)
            .filter(|kind| *kind != TokenKind::Newline)
            .collect()
    }

    #[test]
    fn lexes_pythonic_keywords() {
        assert_eq!(
            kinds("if a != b and not c { } elif d { } else { }"),
            vec![
                TokenKind::If,
                TokenKind::Identifier("a".into()),
                TokenKind::NotEqual,
                TokenKind::Identifier("b".into()),
                TokenKind::And,
                TokenKind::Not,
                TokenKind::Identifier("c".into()),
                TokenKind::LeftBrace,
                TokenKind::RightBrace,
                TokenKind::Elif,
                TokenKind::Identifier("d".into()),
                TokenKind::LeftBrace,
                TokenKind::RightBrace,
                TokenKind::Else,
                TokenKind::LeftBrace,
                TokenKind::RightBrace,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn lexes_alternate_ordering_operators() {
        assert_eq!(
            kinds("a =< b => c = d"),
            vec![
                TokenKind::Identifier("a".into()),
                TokenKind::LessEqual,
                TokenKind::Identifier("b".into()),
                TokenKind::GreaterEqual,
                TokenKind::Identifier("c".into()),
                TokenKind::Assign,
                TokenKind::Identifier("d".into()),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn lexes_ranges_without_breaking_floats() {
        assert_eq!(
            kinds("0..5 1..=3 2.5"),
            vec![
                TokenKind::Int(0),
                TokenKind::DotDot,
                TokenKind::Int(5),
                TokenKind::Int(1),
                TokenKind::DotDotEqual,
                TokenKind::Int(3),
                TokenKind::Float(2.5),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn lexes_power_operator() {
        assert_eq!(
            kinds("2**0.1"),
            vec![
                TokenKind::Int(2),
                TokenKind::StarStar,
                TokenKind::Float(0.1),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn lexes_booleans_and_none() {
        assert_eq!(
            kinds("True False None"),
            vec![
                TokenKind::True,
                TokenKind::False,
                TokenKind::None,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn lexes_matrix_literal_tokens() {
        assert_eq!(
            kinds("mat{r: {a: 1}}"),
            vec![
                TokenKind::Matrix,
                TokenKind::LeftBrace,
                TokenKind::Identifier("r".into()),
                TokenKind::Colon,
                TokenKind::LeftBrace,
                TokenKind::Identifier("a".into()),
                TokenKind::Colon,
                TokenKind::Int(1),
                TokenKind::RightBrace,
                TokenKind::RightBrace,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn skips_comments() {
        let tokens = kinds("# a comment\nx = 1  # trailing\n");
        assert_eq!(
            tokens,
            vec![
                TokenKind::Identifier("x".into()),
                TokenKind::Assign,
                TokenKind::Int(1),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn decodes_escapes_in_text() {
        assert_eq!(
            kinds(r#"print("a\nb")"#),
            vec![
                TokenKind::Identifier("print".into()),
                TokenKind::LeftParen,
                TokenKind::Text("a\nb".into()),
                TokenKind::RightParen,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn tracks_line_numbers_across_newlines() {
        let tokens = lex("x = 1\ny = 2\n").unwrap();
        assert_eq!(tokens[0].line, 1);
        assert_eq!(tokens[5].line, 2);
    }

    #[test]
    fn rejects_unterminated_text() {
        let error = lex(r#"a = "oops"#).unwrap_err();
        assert!(error.message.contains("unterminated text"), "{error}");
    }
}
