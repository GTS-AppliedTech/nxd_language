use super::*;

#[test]
fn accepts_mixed_numeric_comparisons() {
    let source = r#"
MODULE TEST
FUNC MAIN():
    LET TAX SET 9.75
    LET TOTAL SET 100
    LET RESULT1 SET TAX GTE TOTAL
    LET RESULT2 SET TOTAL LTE TAX
"#;

    let result = validate_source(source);

    let errors: Vec<_> = result
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.severity == DiagnosticSeverity::Error)
        .collect();

    assert!(
        errors.is_empty(),
        "Mixed numeric comparisons should be valid: {errors:?}"
    );
}

#[test]
fn rejects_incompatible_comparison_types() {
    let cases = [
        ("9.75 GT true", "NXD-S3002-01"),
        ("100 EQ \"Widget\"", "NXD-S3002-01"),
    ];

    for (expression, expected_code) in cases {
        let source = format!(
            "MODULE TEST\nFUNC MAIN():\n LET RESULT SET {}\n",
            expression
        );

        let result = validate_source(&source);

        assert!(
            result
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == expected_code),
            "Expected {expected_code} for {expression}, got {:?}",
            result.diagnostics
        );
    }
}
