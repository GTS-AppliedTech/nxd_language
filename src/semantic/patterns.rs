use crate::diagnostics::errors::SemanticError;
use crate::ir::nodes::IRMatchArm;
use crate::ir::nodes::IRPatternKind;
use crate::semantic::symbols::{Symbol, SymbolTable, TypeKind};
use crate::semantic::types::check_type;

pub fn validate_match_arms(
    arms: &[IRMatchArm],
    scrutinee_type: &str,
    symbols: &SymbolTable,
) -> Result<(), SemanticError> {
    let type_symbol = symbols.resolve(scrutinee_type);

    for arm in arms {
        match arm.pattern_kind {
            IRPatternKind::Number | IRPatternKind::String => {
                let pattern_type = match arm.pattern_kind {
                    IRPatternKind::Number => {
                        if arm.pattern.contains('.') {
                            "float"
                        } else {
                            "int"
                        }
                    }
                    IRPatternKind::String => "string",
                    _ => unreachable!(),
                };

                if check_type(scrutinee_type, pattern_type).is_err() {
                    return Err(SemanticError::IncompatibleMatchPattern {
                        expected: scrutinee_type.to_string(),
                        actual: pattern_type.to_string(),
                        span: arm.pattern_span.clone(),
                    });
                }
            }

            IRPatternKind::Identifier => {
                if let Some(Symbol::Type { kind, variants, .. }) = type_symbol {
                    if matches!(kind, TypeKind::Enum | TypeKind::Union)
                        && !variants.contains(&arm.pattern)
                    {
                        return Err(SemanticError::InvalidMatchVariant {
                            variant: arm.pattern.clone(),
                            type_name: scrutinee_type.to_string(),
                            span: arm.pattern_span.clone(),
                        });
                    }
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
#[path = "patterns_tests.rs"]
mod tests;
