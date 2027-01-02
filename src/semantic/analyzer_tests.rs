use super::*;
use crate::diagnostics::span::SourceSpan;

#[test]
fn registers_enum_and_union_variants() {
    let mut analyzer = Analyzer::new(TraitRegistry::new());

    let types = vec![
        IRTypeDecl::Enum(IREnum {
            name: "COLOR".to_string(),
            variants: vec!["RED".to_string(), "GREEN".to_string(), "BLUE".to_string()],
        }),
        IRTypeDecl::Union(IRUnion {
            name: "RESULT".to_string(),
            variants: vec![
                IRUnionVariant {
                    kind: "OK".to_string(),
                    fields: vec![],
                },
                IRUnionVariant {
                    kind: "ERR".to_string(),
                    fields: vec![],
                },
            ],
        }),
    ];

    analyzer
        .analyze_types(&types)
        .expect("Type registration should succeed");

    match analyzer.symbols.resolve("COLOR") {
        Some(Symbol::Type { kind, variants, .. }) => {
            assert!(matches!(kind, TypeKind::Enum));
            assert_eq!(variants, &vec!["RED", "GREEN", "BLUE"]);
        }
        _ => panic!("Expected COLOR enum symbol"),
    }

    match analyzer.symbols.resolve("RESULT") {
        Some(Symbol::Type { kind, variants, .. }) => {
            assert!(matches!(kind, TypeKind::Union));
            assert_eq!(variants, &vec!["OK", "ERR"]);
        }
        _ => panic!("Expected RESULT union symbol"),
    }
}

#[test]
fn neg_accepts_numeric_operands() {
    let mut analyzer = Analyzer::new(TraitRegistry::new());

    let cases = [
        (IRLiteral::Int(5), "int"),
        (IRLiteral::Float(2.5), "float"),
    ];

    for (literal, expected_type) in cases {
        let expr = IRExpr::Unary(Box::new(IRUnaryOp {
            kind: "NEG".to_string(),
            expr: Box::new(IRExpr::Literal(literal)),
            span: SourceSpan {
                line: 2,
                column: 15,
                end_line: 2,
                end_column: 18,
            }
        }));

        let result = analyzer.analyze_expr(&expr, false);

        assert_eq!(result.unwrap(), expected_type);
    }
}

#[test]
fn neg_rejects_non_numeric_operands() {
    let mut analyzer = Analyzer::new(TraitRegistry::new());

    let cases = [
        IRLiteral::String("hello".to_string()),
        IRLiteral::Bool(true),
        IRLiteral::None,
    ];

    for literal in cases {
        let expr = IRExpr::Unary(Box::new(IRUnaryOp {
            kind: "NEG".to_string(),
            expr: Box::new(IRExpr::Literal(literal)),
            span: SourceSpan {
                line: 2,
                column: 15,
                end_line: 2,
                end_column: 18,
            }
        }));

        let result = analyzer.analyze_expr(&expr, false);

        match result {
            Err(error @ SemanticError::UnsupportedUnaryOperator { .. }) => {
                assert_eq!(error.code(), "NXD-S3002-03");
                assert!(error.message().contains("Unary operator 'NEG'"));

                assert_eq!(error.line(), 2);
                assert_eq!(error.column(), 15);
                assert_eq!(error.end_line(), 2);
                assert_eq!(error.end_column(), 18);
            }

            other => panic!("Expected NXD-S3002-03, got {:?}", other),
        }
    }
}