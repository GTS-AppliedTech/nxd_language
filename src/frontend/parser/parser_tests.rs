use super::*;

#[test]
fn creates_parser_from_valid_source() {
    let parser = Parser::new("LET VALUE 42\nRETURN VALUE", false)
        .expect("Parser should accept valid lexer input");

    assert_eq!(parser.pos, 0);
    assert_eq!(parser.indent_stack, vec![0]);
    assert!(parser.errors.is_empty());
    assert!(!parser.recover_errors);
    assert!(!parser.tokens.is_empty());
}

#[test]
fn propagates_lexer_errors() {
    let result = Parser::new("LET VALUE @", false);

    assert!(result.is_err());
}

#[test]
fn parses_parenthesized_arithmetic_precedence() {
    let source = "(10 ADD 5) MUL 2";

    let mut parser = Parser::new(source, false).expect("Lexer should accept grouped arithmetic");

    let expr = parser
        .parse_expr()
        .expect("Parser should accept grouped arithmetic");

    match expr {
        AstExpr::Binary(mul) => {
            assert_eq!(mul.kind, "MUL");

            match *mul.left {
                AstExpr::Binary(add) => {
                    assert_eq!(add.kind, "ADD");
                }
                _ => panic!("Expected ADD as left operand of MUL"),
            }
        }
        _ => panic!("Expected MUL as root expression"),
    }
}

#[test]
fn parses_parenthesized_logical_precedence() {
    let source = "(true OR false) AND true";

    let mut parser = Parser::new(source, false).expect("Lexer should accept grouped logic");

    let expr = parser
        .parse_expr()
        .expect("Parser should accept grouped logic");

    match expr {
        AstExpr::Binary(and) => {
            assert_eq!(and.kind, "AND");

            match *and.left {
                AstExpr::Binary(or) => {
                    assert_eq!(or.kind, "OR");
                }
                _ => panic!("Expected OR as left operand of AND"),
            }
        }
        _ => panic!("Expected AND as root expression"),
    }
}

#[test]
fn rejects_invalid_type_declaration_kind() {
    let mut parser =
        Parser::new("TYPE EXAMPLE INVALID", false).expect("Lexer should accept the source");

    let error = parser
        .parse_type_decl()
        .expect_err("Invalid type declaration must fail");

    assert_eq!(error.code, "NXD-P1003");
    assert!(error.message.contains("INVALID"));
}

#[test]
fn rejects_incomplete_type_declaration() {
    let mut parser = Parser::new("TYPE EXAMPLE", false).expect("Lexer should accept the source");

    let error = parser
        .parse_type_decl()
        .expect_err("Incomplete type declaration must fail");

    assert_eq!(error.code, "NXD-P1003");
    assert!(error.message.contains("EOF"));
}

#[test]
fn rejects_invalid_none_literal_spellings() {
    for invalid in ["nil", "null"] {
        let source = format!("LET VALUE SET {}", invalid);

        let error = parse(&source).expect_err("Invalid none literal must be rejected");

        assert_eq!(error.code, "NXD-P1009-09");
        assert!(error.message.contains(invalid));
    }
}

#[test]
fn accepts_valid_none_literal() {
    let source = "LET VALUE SET none";

    parse(source).expect("Lowercase none must be accepted");
}

#[test]
fn rejects_invalid_boolean_literal_spellings() {
    for (invalid, expected) in [("yes", "true"), ("no", "false")] {
        let source = format!("LET ENABLE SET {}", invalid);

        let error = parse(&source).expect_err("Invalid boolean literal must be rejected");

        assert_eq!(error.code, "NXD-P1009-08");
        assert!(error.message.contains(invalid));
        assert!(
            error
                .message
                .contains(&format!("Use '{}' instead.", expected))
        );
    }
}

#[test]
fn accepts_valid_boolean_literals() {
    for valid in ["true", "false"] {
        let source = format!("LET ENABLE SET {}", valid);

        parse(&source).expect("Valid boolean literal must be accepted");
    }
}

#[test]
fn classifies_match_patterns() {
    let cases = [
        ("42", "number"),
        (r#""TEXT""#, "string"),
        ("SUCCESS", "identifier"),
    ];

    for (source, expected) in cases {
        let mut parser = Parser::new(source, false).expect("Lexer should accept MATCH pattern");

        let (pattern, span) = parser
            .parse_pattern()
            .expect("Parser should classify MATCH pattern");

        match (pattern, expected) {
            (AstPattern::Number(value), "number") => {
                assert_eq!(value, "42");
            }
            (AstPattern::String(value), "string") => {
                assert_eq!(value, r#""TEXT""#);
            }
            (AstPattern::Identifier(value), "identifier") => {
                assert_eq!(value, "SUCCESS");
            }
            _ => panic!("Unexpected MATCH pattern classification"),
        }

        assert_eq!(span.line, 1);
        assert_eq!(span.column, 1);
    }
}
