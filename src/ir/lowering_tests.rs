use super::*;
use std::collections::HashMap;

#[test]
fn lowers_integer_literal() {
    let ast = AstLiteral::Int(42);

    let ir = lower_literal(&ast);

    match ir {
        IRLiteral::Int(value) => {
            assert_eq!(value, 42);
        }
        _ => panic!("Expected IRLiteral::Int"),
    }
}

#[test]
fn lowers_map_literal() {
    let mut map = HashMap::new();

    map.insert(
        "name".to_string(),
        AstExpr::Literal(AstLiteral::String("gabby".to_string())),
    );

    let ast = AstLiteral::Map(map);

    let ir = lower_literal(&ast);

    match ir {
        IRLiteral::Map(entries) => {
            assert_eq!(entries.len(), 1);
            assert!(entries.contains_key("name"));
        }
        _ => panic!("Expected IRLiteral::Map"),
    }
}

#[test]
fn lowers_lambda_literal() {
    let ast = AstLiteral::Lambda {
        params: vec!["x".to_string(), "y".to_string()],

        body: Box::new(AstExpr::Literal(AstLiteral::Int(42))),
    };

    let ir = lower_literal(&ast);

    match ir {
        IRLiteral::Lambda { params, body } => {
            assert_eq!(params.len(), 2);

            match *body {
                IRExpr::Literal(IRLiteral::Int(42)) => {}
                _ => panic!("Expected lambda body to be Int(42)"),
            }
        }

        _ => panic!("Expected IRLiteral::Lambda"),
    }
}

#[test]
fn lowers_var_preserves_span() {
    let ast = AstExpr::Var(AstVar {
        name: "TEST".to_string(),
        line: 10,
        column: 5,
    });

    let ir = lower_expr(&ast);

    match ir {
        IRExpr::Var(var) => {
            assert_eq!(var.name, "TEST");
            assert_eq!(var.span.line, 10);
            assert_eq!(var.span.column, 5);
            assert_eq!(var.span.end_line, 10);
            assert_eq!(var.span.end_column, 9);
        }

        _ => panic!("Expected IRExpr::Var"),
    }
}

#[test]
fn lowers_function_metadata() {
    let ast = AstFunction {
        name: "TEST".to_string(),
        name_span: SourceSpan {
            line: 1,
            column: 6,
            end_line: 1,
            end_column: 10,
        },

        span: SourceSpan {
            line: 1,
            column: 6,
            end_line: 1,
            end_column: 10,
        },

        params: vec![AstParam {
            name: "x".to_string(),
            ty: "INT".to_string(),
            span: SourceSpan {
                line: 1,
                column: 1,
                end_line: 1,
                end_column: 2,
            },
        }],

        return_type: Some("INT".to_string()),

        body: vec![],

        is_async: true,
    };

    let ir = lower_function(&ast);

    assert_eq!(ir.name, "TEST");

    assert_eq!(ir.return_type, Some("INT".to_string()));

    assert!(ir.is_async);

    assert_eq!(ir.params.len(), 1);

    assert_eq!(ir.params[0].name, "x");
}

#[test]
fn lowers_match_preserves_pattern_span() {
    let pattern_span = SourceSpan {
        line: 10,
        column: 9,
        end_line: 10,
        end_column: 16,
    };

    let ast = AstStatement::Match(AstMatch {
        scrutinee: AstExpr::Var(AstVar {
            name: "VALUE".to_string(),
            line: 9,
            column: 7,
        }),
        arms: vec![AstMatchArm {
            pattern: AstPattern::Identifier("SUCCESS".to_string()),
            pattern_span: pattern_span.clone(),
            body: vec![],
        }],
        otherwise: None,
        span: SourceSpan {
            line: 9,
            column: 1,
            end_line: 9,
            end_column: 6,
        },
    });

    let ir = lower_statement(&ast);

    match ir {
        IRStatement::Match(m) => {
            assert_eq!(m.arms.len(), 1);
            assert_eq!(m.arms[0].pattern, "SUCCESS");
            assert_eq!(m.arms[0].pattern_span.line, 10);
            assert_eq!(m.arms[0].pattern_span.column, 9);
            assert_eq!(m.arms[0].pattern_span.end_line, 10);
            assert_eq!(m.arms[0].pattern_span.end_column, 16);
        }

        _ => panic!("Expected IRStatement::Match"),
    }
}
