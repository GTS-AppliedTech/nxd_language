use super::*;

#[test]
fn completes_struct_members() {
    let source = r#"
MODULE TEST

TYPE PERSON STRUCT:
    NAME: string
    AGE: int

FUNC MAIN():
    LET P SET PERSON {
        NAME: "Gabriel",
        AGE: 42
    }

    P.
"#;

    let line = source.lines().position(|line| line.trim() == "P.").unwrap() as u32 + 1;

    let column = source
        .lines()
        .nth((line - 1) as usize)
        .unwrap()
        .chars()
        .count() as u32
        + 1;

    let target = member_target_at_position(source, line, column);

    assert_eq!(target, Some("P".to_string()));

    let words = member_completion_words(source, line, column);

    assert_eq!(words, Some(vec!["AGE".to_string(), "NAME".to_string(),]));
}

#[test]
fn detects_object_initializer_type() {
    let source = r#"
    MODULE TEST

    TYPE PERSON STRUCT:
        NAME: string
        AGE: int

    FUNC MAIN():
        LET P SET PERSON {
            NAME: "gabriel",

        }
    "#;

    let line = source
        .lines()
        .position(|line| line.contains("NAME: \"gabriel\""))
        .unwrap() as u32
        + 2;

    let column = 1;

    let type_name = object_initializer_type_at_position(source, line, column);

    assert_eq!(type_name, Some("PERSON".to_string()));
}

#[test]
fn completes_remaining_object_initializer_fields() {
    let source = r#"
    MODULE TEST

    TYPE PERSON STRUCT:
        NAME: string
        AGE: int

    FUNC MAIN():
        LET P SET PERSON {
            NAME: "gabriel",

        }
    "#;

    let line = source
        .lines()
        .position(|line| line.contains("NAME: \"gabriel\""))
        .unwrap() as u32
        + 2;

    let column = 1;

    let words = object_initializer_completion_words(source, line, column);

    assert_eq!(words, Some(vec!["AGE".to_string()]));
}

#[test]
fn detects_expected_first_call_argument_type() {
    let source = r#"
    MODULE TEST

    FUNC CALCULATE(X: float, Y: float):
        RETURN X ADD Y

    FUNC MAIN():
        LET TOTAL SET 20
        CONST TAX SET 9.75
        LET NAME SET "Widget"

        CALCULATE(
    "#;

    let line = source
        .lines()
        .position(|source_line| source_line.trim() == "CALCULATE(")
        .expect("call line should exist") as u32
        + 1;

    let column = source
        .lines()
        .nth((line - 1) as usize)
        .expect("call line should exist")
        .chars()
        .count() as u32
        + 1;

    assert_eq!(
        expected_call_argument_type_at_position(source, line, column,),
        Some("float".to_string()),
    );
}

#[test]
fn completes_scope_inside_first_call_argument() {
    let source = r#"
    MODULE TEST

    FUNC CALCULATE(X: float, Y: float):
        RETURN X ADD Y

    FUNC MAIN():
        LET TOTAL SET 20
        CONST TAX SET 9.75
        LET NAME SET "Widget"

        CALCULATE(
    "#;

    let line = source
        .lines()
        .position(|source_line| source_line.trim() == "CALCULATE(")
        .expect("call line should exist") as u32
        + 1;

    let column = source
        .lines()
        .nth((line - 1) as usize)
        .expect("call line should exist")
        .chars()
        .count() as u32
        + 1;

    let completions =
        scope_completion_words(source, line, column).expect("scope completion should recover");

    let names: Vec<_> = completions.iter().map(|item| item.name.as_str()).collect();

    assert!(names.contains(&"TOTAL"));
    assert!(names.contains(&"TAX"));
    assert!(names.contains(&"NAME"));
}

#[test]
fn completes_boolean_scope_with_types() {
    let source = r#"
    MODULE TEST

    FUNC MAIN():
        LET ACTIVE SET true
        LET READY SET false

        ACTIVE
    "#;

    let line = source
        .lines()
        .position(|line| line.trim() == "ACTIVE")
        .unwrap() as u32
        + 1;

    let column = source
        .lines()
        .nth((line - 1) as usize)
        .unwrap()
        .chars()
        .count() as u32
        + 1;

    let completions = scope_completion_words(source, line, column)
        .expect("Boolean scope completion should recover");

    assert!(
        completions
            .iter()
            .any(|item| item.name == "ACTIVE" && item.ty == "bool")
    );

    assert!(
        completions
            .iter()
            .any(|item| item.name == "READY" && item.ty == "bool")
    );
}
#[test]
fn detects_boolean_operator_operand_type() {
    let source = r#"
    MODULE TEST

    FUNC MAIN():
        LET ACTIVE SET true
        LET READY SET false

        ACTIVE 
    "#;

    let line = source
        .lines()
        .position(|line| line.trim() == "ACTIVE")
        .unwrap() as u32
        + 1;

    let column = source
        .lines()
        .nth((line - 1) as usize)
        .unwrap()
        .chars()
        .count() as u32
        + 1;

    let result = operator_left_operand_type_at_position(source, line, column);

    assert_eq!(result.as_deref(), Some("bool"));
}

#[test]
fn detects_literal_operator_operand_types() {
    let cases = [
        ("5", "int"),
        ("5.5", "float"),
        ("\"hello world\"", "string"),
        ("true", "bool"),
        ("false", "bool"),
    ];

    for (literal, expected_type) in cases {
        let source = format!("MODULE TEST\nFUNC MAIN():\n {} \n", literal);

        let line = 3;
        let column = source
            .lines()
            .nth((line - 1) as usize)
            .unwrap()
            .chars()
            .count() as u32
            + 1;

        let result = operator_left_operand_type_at_position(&source, line as u32, column);

        assert_eq!(
            result.as_deref(),
            Some(expected_type),
            "Incorrect operand type for {literal}"
        );
    }
}

#[test]
fn completes_scope_after_let_set() {
    let source = r#"
    MODULE TEST
    FUNC MAIN():
        LET TOTAL SET 100
        LET RESULT SET 
    "#;

    let line = source
        .lines()
        .position(|line| line.trim() == "LET RESULT SET")
        .unwrap() as u32
        + 1;

    let column = source
        .lines()
        .nth((line - 1) as usize)
        .unwrap()
        .chars()
        .count() as u32
        + 1;

    let completions = scope_completion_words(source, line, column)
        .expect("scope completion should recover after SET");

    assert!(
        completions.iter().any(|item| item.name == "TOTAL"),
        "TOTAL should be available after LET RESULT SET"
    );

    assert!(
        !completions.iter().any(|item| item.name == "RESULT"),
        "RESULT must not be suggested inside its own initializer"
    );
}

#[test]
fn completes_scope_inside_return_expression() {
    let source = r#"
    MODULE TEST

    FUNC CALCULATE(X: float, Y: float):
        LET TOTAL SET 100
        CONST TAX SET 9.75
        RETURN TOT
    "#;

    let line = source
        .lines()
        .position(|line| line.trim() == "RETURN TOT")
        .expect("RETURN line should exist") as u32
        + 1;

    let column = source
        .lines()
        .nth((line - 1) as usize)
        .unwrap()
        .chars()
        .count() as u32
        + 1;

    let completions = scope_completion_words(source, line, column)
        .expect("Scope completion should recover inside RETURN");

    let names: Vec<_> = completions.iter().map(|item| item.name.as_str()).collect();

    assert!(names.contains(&"TOTAL"), "Missing TOTAL");
    assert!(names.contains(&"TAX"), "Missing TAX");
    assert!(names.contains(&"X"), "Missing parameter X");
    assert!(names.contains(&"Y"), "Missing parameter Y");
}
