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
