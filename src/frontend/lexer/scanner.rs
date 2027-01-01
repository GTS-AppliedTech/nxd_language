use regex::Regex;

use crate::diagnostics::span::SourceSpan;
use crate::frontend::lexer::token::Token;
use crate::frontend::lexer::token_kind::{TOKEN_SPEC, TokenKind};

#[derive(Debug)]
pub struct LexerError {
    pub message: String,
    pub span: SourceSpan,
}

impl std::fmt::Display for LexerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for LexerError {}

pub fn strip_line_comments(source: &str) -> String {
    // Removes NXD // line comments while preserving:
    // - newline characters
    // - // inside string literals
    // - escaped quotation marks inside strings

    let mut output = String::new();
    let chars: Vec<char> = source.chars().collect();

    let mut index = 0;
    let mut in_string = false;
    let mut escaped = false;

    while index < chars.len() {
        let ch = chars[index];

        if in_string {
            output.push(ch);

            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }

            index += 1;
            continue;
        }

        if ch == '"' {
            in_string = true;
            output.push(ch);
            index += 1;
            continue;
        }

        if ch == '/' && index + 1 < chars.len() && chars[index + 1] == '/' {
            // Skip both slash characters.

            index += 2;

            // Skip comment contents, but do not consume the newline.

            while index < chars.len() && chars[index] != '\r' && chars[index] != '\n' {
                index += 1;
            }

            continue;
        }

        output.push(ch);
        index += 1;
    }

    output
}

pub fn lex(src: &str) -> Result<Vec<Token>, LexerError> {
    let src = strip_line_comments(src);

    eprintln!("=== STRIPPED SOURCE ===");
    eprintln!("{}", src);
    eprintln!("=======================");

    // Compile each TOKEN_SPEC entry as a regex that must match
    // at the beginning of the remaining source.

    let rules: Result<Vec<(TokenKind, Regex)>, String> = TOKEN_SPEC
        .iter()
        .map(|rule| {
            let anchored_pattern = format!(r"^(?:{})", rule.pattern);

            Regex::new(&anchored_pattern)
                .map(|regex| (rule.kind, regex))
                .map_err(|error| format!("Invalid lexer regex {:?}: {}", rule.pattern, error))
        })
        .collect();

    let rules = rules.map_err(|message| LexerError {
        message,
        span: SourceSpan {
            line: 1,
            column: 1,
            end_line: 1,
            end_column: 1,
        },
    })?;

    let mut tokens = Vec::new();

    let mut position = 0;
    let mut line = 1;
    let mut column = 1;

    while position < src.len() {
        let remaining_source = &src[position..];
        let mut matched_rule: Option<(TokenKind, &str)> = None;

        for (kind, regex) in &rules {
            if let Some(regex_match) = regex.find(remaining_source) {
                let value = regex_match.as_str();

                let should_replace = matched_rule
                    .as_ref()
                    .map(|(_, current_value)| value.len() > current_value.len())
                    .unwrap_or(true);

                if should_replace {
                    matched_rule = Some((*kind, value));
                }
            }
        }

        let Some((kind, value)) = matched_rule else {
            return Err(LexerError {
                message: format!(
                    "NXD-L4002: Unable to tokenize source at line {}, column {}",
                    line, column
                ),
                span: SourceSpan {
                    line,
                    column,
                    end_line: line,
                    end_column: column + 1,
                },
            });
        };

        let character_count = value.chars().count();

        match kind {
            TokenKind::InvalidIdent => {
                return Err(LexerError {
                    message: format!(
                        "NXD-L4001: Invalid mixed-case identifier '{}'. NXD identifiers must be uppercase.",
                        value
                    ),
                    span: SourceSpan {
                        line,
                        column,
                        end_line: line,
                        end_column: column + character_count as u32,
                    },
                });
            }

            TokenKind::Skip => {
                column += character_count as u32;
            }

            TokenKind::Newline => {
                tokens.push(Token {
                    kind,
                    lexeme: value.to_string(),
                    line,
                    column,
                });

                line += 1;
                column = 1;
            }

            TokenKind::Mismatch => {
                return Err(LexerError {
                    message: format!("NXD-L4003: Unexpected character {:?}", value),
                    span: SourceSpan {
                        line,
                        column,
                        end_line: line,
                        end_column: column + character_count as u32,
                    },
                });
            }
            _ => {
                tokens.push(Token {
                    kind,
                    lexeme: value.to_string(),
                    line,
                    column,
                });

                column += character_count as u32;
            }
        }

        // Regex positions and string slices use byte offsets,
        // so advance by the matched string's byte length.

        position += value.len();
    }

    tokens.push(Token {
        kind: TokenKind::Eof,
        lexeme: String::new(),
        line,
        column,
    });

    Ok(tokens)
}

#[cfg(test)]
#[path = "scanner_tests.rs"]
mod tests;
