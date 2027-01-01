use super::*;
use crate::diagnostics::span::SourceSpan;
use std::collections::HashMap;

#[test]
fn validates_enum_and_union_variants() {
    let cases = [
        (
            "COLOR",
            TypeKind::Enum,
            vec!["RED", "GREEN", "BLUE"],
            "RED",
            true,
        ),
        (
            "COLOR",
            TypeKind::Enum,
            vec!["RED", "GREEN", "BLUE"],
            "PURPLE",
            false,
        ),
        ("RESULT", TypeKind::Union, vec!["OK", "ERR"], "OK", true),
        (
            "RESULT",
            TypeKind::Union,
            vec!["OK", "ERR"],
            "UNKNOWN",
            false,
        ),
    ];

    for (type_name, kind, variants, pattern, valid) in cases {
        let mut symbols = SymbolTable::new();

        symbols.define(
            type_name,
            Symbol::Type {
                name: type_name.to_string(),
                kind,
                fields: HashMap::new(),
                variants: variants.iter().map(|v| v.to_string()).collect(),
            },
        );

        let arms = vec![IRMatchArm {
            pattern: pattern.to_string(),
            pattern_kind: IRPatternKind::Identifier,
            pattern_span: SourceSpan {
                line: 3,
                column: 10,
                end_line: 3,
                end_column: 10 + pattern.len() as u32,
            },
            body: vec![],
        }];

        let result = validate_match_arms(&arms, type_name, &symbols);

        if valid {
            assert!(result.is_ok(), "Expected {} to be valid", pattern);
        } else {
            let error = result.expect_err("Invalid variant must fail");

            assert_eq!(error.code(), "NXD-S3009-01");
            assert_eq!(error.line(), 3);
            assert_eq!(error.column(), 10);
            assert_eq!(error.end_line(), 3);
            assert_eq!(error.end_column(), 10 + pattern.len() as u32);
        }
    }
}

#[test]
fn validates_match_pattern_type_compatibility() {
    let cases = [
        ("int", "42", IRPatternKind::Number, true),
        ("int", r#""HELLO""#, IRPatternKind::String, false),
        ("string", r#""HELLO""#, IRPatternKind::String, true),
        ("string", "42", IRPatternKind::Number, false),
    ];

    for (scrutinee_type, pattern, pattern_kind, valid) in cases {
        let arms = vec![IRMatchArm {
            pattern: pattern.to_string(),
            pattern_kind,
            pattern_span: SourceSpan {
                line: 3,
                column: 10,
                end_line: 3,
                end_column: 10 + pattern.len() as u32,
            },
            body: vec![],
        }];

        let symbols = SymbolTable::new();
        let result = validate_match_arms(&arms, scrutinee_type, &symbols);

        if valid {
            assert!(result.is_ok());
        } else {
            let error = result.expect_err("Incompatible pattern must fail");

            assert_eq!(error.code(), "NXD-S3009-03");
            assert_eq!(error.line(), 3);
            assert_eq!(error.column(), 10);
            assert_eq!(error.end_column(), 10 + pattern.len() as u32);
        }
    }
}
