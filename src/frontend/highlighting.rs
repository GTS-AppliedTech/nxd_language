use crate::diagnostics::parser::parse_with_diagnostics;
use crate::diagnostics::span::SourceSpan;
use crate::diagnostics::validation::build_ir;
use crate::frontend::completion::resolve_tooling_symbol_at_position;
use crate::frontend::lexer::scanner::lex;
use crate::frontend::lexer::token_kind::TokenKind;
use crate::orchestrator::tooling_analysis_from_ir;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SemanticTokenKind {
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

pub fn collect_semantic_tokens(source: &str) -> Vec<SemanticToken> {
    let Ok(tokens) = lex(source) else {
        return Vec::new();
    };

    let parameters: Vec<(String, u32, u32)> = parse_with_diagnostics(source)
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

    let function_names: Vec<String> = parse_with_diagnostics(source)
        .ok()
        .map(|(_, _, functions, _)| {
            functions
                .iter()
                .map(|function| function.name.clone())
                .collect()
        })
        .unwrap_or_default();

    let tooling =
        parse_with_diagnostics(source)
            .ok()
            .and_then(|(module, ast_types, functions, _)| {
                let ir_root = build_ir(&module, &ast_types, &functions);
                tooling_analysis_from_ir(&ir_root).ok()
            });

    tokens
        .iter()
        .filter_map(|token| {
            let kind = match token.kind {
                TokenKind::LowType => SemanticTokenKind::Type,

                TokenKind::Ident => {
                    let tooling = tooling.as_ref()?;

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
