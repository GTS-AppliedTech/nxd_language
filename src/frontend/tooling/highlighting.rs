use crate::diagnostics::parser::parse_with_diagnostics;
use crate::diagnostics::span::SourceSpan;
use crate::diagnostics::validation::build_ir;
use crate::frontend::ast::nodes::AstStatement;
use crate::frontend::lexer::scanner::lex;
use crate::frontend::lexer::token_kind::TokenKind;
use crate::frontend::tooling::completion::resolve_tooling_symbol_at_position;
use crate::orchestrator::tooling_analysis_partial_from_ir;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SemanticTokenKind {
    Module,
    Variable,
    Constant,
    Parameter,
    Function,
    Type,
}

#[derive(Clone, Debug)]
pub struct SemanticToken {
    pub kind: SemanticTokenKind,
    pub span: SourceSpan,
}

fn recover_trailing_decimal(source: &str) -> Option<String> {
    let tokens = lex(source).ok()?;

    for window in tokens.windows(3) {
        let [number, dot, closing] = window else {
            continue;
        };

        if number.kind != TokenKind::Number
            || dot.kind != TokenKind::Dot
            || closing.kind != TokenKind::RParen
        {
            continue;
        }

        if number.line != dot.line || dot.line != closing.line {
            continue;
        }

        if number.span().end_column != dot.column || dot.span().end_column != closing.column {
            continue;
        }

        let mut recovered = source.to_string();

        let line_start = source
            .split_inclusive('\n')
            .take((dot.line - 1) as usize)
            .map(str::len)
            .sum::<usize>();

        let line_text = source[line_start..].split('\n').next()?;

        let column_offset = line_text
            .char_indices()
            .nth((dot.column - 1) as usize)
            .map(|(offset, _)| offset)?;

        let offset = line_start + column_offset;

        recovered.insert(offset + 1, '0');

        return Some(recovered);
    }

    None
}

pub fn collect_semantic_tokens(source: &str) -> Vec<SemanticToken> {
    let Ok(tokens) = lex(source) else {
        return Vec::new();
    };

    let parsed = match parse_with_diagnostics(source) {
        Ok(result) if result.3.is_empty() => Ok(result),

        Ok(result) => {
            if let Some(recovered_source) = recover_trailing_decimal(source) {
                parse_with_diagnostics(&recovered_source).or(Ok(result))
            } else {
                Ok(result)
            }
        }

        Err(original_error) => {
            if let Some(recovered_source) = recover_trailing_decimal(source) {
                parse_with_diagnostics(&recovered_source).or(Err(original_error))
            } else {
                Err(original_error)
            }
        }
    };

    let module_info = parsed
        .as_ref()
        .ok()
        .map(|(module, _, _, _)| (module.name.clone(), module.name_span.clone()));

    let parameters: Vec<(String, u32, u32)> = parsed
        .as_ref()
        .ok()
        .map(|(_, _, functions, _)| {
            functions
                .iter()
                .flat_map(|function| {
                    function.params.iter().map(move |param| {
                        (
                            param.name.clone(),
                            function.span.line,
                            function.span.end_line,
                        )
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    let function_names: Vec<String> = parsed
        .as_ref()
        .ok()
        .map(|(_, _, functions, _)| {
            functions
                .iter()
                .map(|function| function.name.clone())
                .collect()
        })
        .unwrap_or_default();

    let tooling = parsed
        .as_ref()
        .ok()
        .map(|(module, ast_types, functions, _)| {
            let ir_root = build_ir(module, ast_types, functions);
            tooling_analysis_partial_from_ir(&ir_root)
        });

    let declarations = parsed
        .as_ref()
        .ok()
        .map(|(_, _, functions, _)| {
            functions
                .iter()
                .flat_map(|function| function.body.iter())
                .filter_map(|statement| match statement {
                    AstStatement::Let(stmt) => Some((
                        stmt.name.clone(),
                        stmt.line,
                        stmt.column,
                        SemanticTokenKind::Variable,
                    )),
                    AstStatement::Const(stmt) => Some((
                        stmt.name.clone(),
                        stmt.line,
                        stmt.column,
                        SemanticTokenKind::Constant,
                    )),
                    _ => None,
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    tokens
        .iter()
        .filter_map(|token| {
            let kind = match token.kind {
                TokenKind::LowType => SemanticTokenKind::Type,

                TokenKind::Ident => {
                    let tooling = tooling.as_ref()?;

                    if let Some((name, span)) = &module_info {
                        if token.lexeme == *name
                            && token.line == span.line
                            && token.column == span.column
                            && span.line != 0
                        {
                            return Some(SemanticToken {
                                kind: SemanticTokenKind::Module,
                                span: token.span(),
                            });
                        }
                    }

                    if function_names.contains(&token.lexeme) {
                        return Some(SemanticToken {
                            kind: SemanticTokenKind::Function,
                            span: token.span(),
                        });
                    }

                    if parameters.iter().any(|(name, start_line, end_line)| {
                        name == &token.lexeme
                            && token.line >= *start_line
                            && token.line <= *end_line
                    }) {
                        return Some(SemanticToken {
                            kind: SemanticTokenKind::Parameter,
                            span: token.span(),
                        });
                    }

                    if let Some((_, _, _, kind)) =
                        declarations.iter().find(|(name, line, column, _)| {
                            name == &token.lexeme && *line == token.line && *column == token.column
                        })
                    {
                        return Some(SemanticToken {
                            kind: *kind,
                            span: token.span(),
                        });
                    }

                    let (_, is_constant) =
                        resolve_tooling_symbol_at_position(tooling, &token.lexeme, token.line)?;

                    if is_constant {
                        SemanticTokenKind::Constant
                    } else {
                        SemanticTokenKind::Variable
                    }
                }

                _ => return None,
            };

            Some(SemanticToken {
                kind,
                span: token.span(),
            })
        })
        .collect()
}
