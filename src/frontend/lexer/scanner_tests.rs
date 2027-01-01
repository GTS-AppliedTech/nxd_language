use super::*;

#[test]
fn strips_line_comments() {
    let source = "LET VALUE // remove this\nRETURN VALUE";

    let stripped = strip_line_comments(source);

    assert_eq!(stripped, "LET VALUE \nRETURN VALUE");
}

#[test]
fn preserves_comment_markers_inside_strings() {
    let source = r#"LET MESSAGE "https://example.com" // remove this"#;

    let stripped = strip_line_comments(source);

    assert_eq!(stripped, r#"LET MESSAGE "https://example.com" "#);
}

#[test]
fn preserves_escaped_quotes_inside_strings() {
    let source = r#"LET MESSAGE "She said \"hello // world\"" // remove"#;

    let stripped = strip_line_comments(source);

    assert_eq!(stripped, r#"LET MESSAGE "She said \"hello // world\"" "#);
}

#[test]
fn lexes_basic_nxd_source() {
    let source = "LET VALUE 42\nRETURN VALUE";

    let tokens = lex(source).expect("Lexer should accept valid NXD source");

    assert_eq!(tokens[0].kind, TokenKind::Keyword);
    assert_eq!(tokens[0].lexeme, "LET");
    assert_eq!(tokens[0].line, 1);
    assert_eq!(tokens[0].column, 1);

    assert_eq!(tokens[1].kind, TokenKind::Ident);
    assert_eq!(tokens[1].lexeme, "VALUE");

    assert_eq!(tokens[2].kind, TokenKind::Number);
    assert_eq!(tokens[2].lexeme, "42");

    assert_eq!(tokens[3].kind, TokenKind::Newline);
    assert_eq!(tokens[3].line, 1);

    assert_eq!(tokens[4].kind, TokenKind::Keyword);
    assert_eq!(tokens[4].lexeme, "RETURN");
    assert_eq!(tokens[4].line, 2);
    assert_eq!(tokens[4].column, 1);

    assert_eq!(tokens[5].kind, TokenKind::Ident);
    assert_eq!(tokens[5].lexeme, "VALUE");

    assert_eq!(tokens[6].kind, TokenKind::Eof);
}

#[test]
fn rejects_invalid_characters() {
    let error = lex("LET VALUE @").expect_err("Lexer should reject @");

    assert!(error.message.contains("Unexpected character"));
    assert_eq!(error.span.line, 1);
    assert_eq!(error.span.column, 11);
    assert_eq!(error.span.end_line, 1);
    assert_eq!(error.span.end_column, 12);
}

#[test]
fn accepts_uppercase_identifier() {
    let tokens = lex("MY_VALUE").expect("Valid uppercase identifier");

    assert_eq!(tokens[0].kind, TokenKind::Ident);
    assert_eq!(tokens[0].lexeme, "MY_VALUE");
}

#[test]
fn rejects_mixed_case_identifier() {
    for name in ["MyValue", "myValue", "None"] {
        let error = lex(name).expect_err("Mixed-case identifier must fail");

        assert!(error.message.contains("NXD-L4001"));
        assert!(error.message.contains(name));

        assert_eq!(error.span.line, 1);
        assert_eq!(error.span.column, 1);
        assert_eq!(error.span.end_column, name.len() as u32 + 1);
    }
}

#[test]
fn preserves_lowercase_literals_and_types() {
    for name in ["true", "false", "none", "int", "float", "string", "bool"] {
        let tokens = lex(name).expect("Valid lowercase token");

        assert_eq!(tokens[0].lexeme, name);
        assert_ne!(tokens[0].kind, TokenKind::InvalidIdent);
    }
}

#[test]
fn preserves_string_contents() {
    let tokens = lex(r#""MyValue None myValue""#)
        .expect("String contents should not be treated as identifiers");

    assert_eq!(tokens[0].kind, TokenKind::String);
    assert_eq!(tokens[0].lexeme, r#""MyValue None myValue""#);
}

#[test]
fn preserves_invalid_none_tokens_for_parser() {
    for name in ["nil", "null"] {
        let tokens = lex(name).expect("Lexer should preserve parser diagnostics");

        assert_eq!(tokens[0].lexeme, name);
        assert_eq!(tokens[0].kind, TokenKind::LowName);
    }
}
