use nxd_language::frontend::tooling::highlighting::collect_semantic_tokens;

fn main() {
    let cases = [
        ("VALID", "CALCULATE(5.5, 10.0)"),
        ("VALID", "CALCULATE(5.5 ADD 10.0)"),
        ("TRAILING_DOT", "CALCULATE(5.5 ADD 10.)"),
        ("TYPE_MISMATCH", "CALCULATE(5.5 ADD 10)"),
    ];

    for (label, expression) in cases {
        let source = format!(
            "MODULE TEST\nFUNC CALCULATE(X: float, Y: float):\n    RETURN X ADD Y\nFUNC MAIN():\n    LET TOTAL SET 100\n    CONST TAX SET 9.75\n    LET RESULT SET {}\n",
            expression
        );
        let tokens = collect_semantic_tokens(&source);

        println!("\n=== {label} ===");
        println!("Total semantic tokens: {}", tokens.len());

        for token in tokens {
            println!(
                "{:?} at {}:{}",
                token.kind, token.span.line, token.span.column
            );
        }
    }
}
