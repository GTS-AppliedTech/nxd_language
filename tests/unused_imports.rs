use nxd_language::diagnostics::severity::DiagnosticSeverity;
use nxd_language::diagnostics::validation::validate_source;
use nxd_language::diagnostics::warnings::find_unused_imports;
use nxd_language::frontend::parser::parser::parse;
use nxd_language::ir::compiler::compile_to_ir;

fn unused_lines(source: &str) -> Vec<u32> {
    let (module, _, _) = parse(source).expect("valid NXD");
    find_unused_imports(&module)
        .iter()
        .map(|warning| warning.span.line)
        .collect()
}

#[test]
fn validation_reports_the_whole_declaration_without_blocking_lowering() {
    let source = "MODULE DEMO\nIMPORT STD.IO AS OUT\nFUNC MAIN()\n    RETURN 0\n";
    let validation = validate_source(source);
    assert_eq!(validation.diagnostics.len(), 1);
    let warning = &validation.diagnostics[0];
    assert_eq!(warning.code, "NXD-W2004");
    assert_eq!(warning.severity, DiagnosticSeverity::Warning);
    assert!(warning.message.contains("STD.IO AS OUT"));
    let span = &warning.span;
    assert_eq!((span.line, span.column), (2, 1));
    assert_eq!((span.end_line, span.end_column), (2, 21));

    let ir = compile_to_ir(source).expect("unused imports are warnings");
    assert_eq!(ir.module.imports[0].path, "STD.IO");
    assert_eq!(ir.module.imports[0].alias.as_deref(), Some("OUT"));
}

#[test]
fn a_qualified_path_does_not_use_its_siblings_or_the_member_name_alone() {
    let source =
        "IMPORT STD.IO\nIMPORT STD.NET\nIMPORT STD.IO.EXTRA\nIMPORT FORMAT\nRETURN STD.IO.FORMAT\n";
    assert_eq!(unused_lines(source), [2, 3, 4]);
}

#[test]
fn aliases_and_unqualified_symbols_work_in_nested_expressions() {
    let source = "IMPORT STD.IO AS OUT\nIMPORT IO\nIMPORT STD.PACK\nIMPORT UPPER\nIMPORT VALUE\n\
                  FUNC MAIN()\n    RETURN PACK([OUT.VALUE]) PIPE UPPER\n";
    assert_eq!(unused_lines(source), [2, 5]);
}

#[test]
fn names_in_comments_strings_or_local_bindings_do_not_count() {
    let source = "IMPORT LOG\nIMPORT MSG\nIMPORT DATA AS D\nIMPORT ARG\n\
                  FUNC MAIN(ARG)\n    LET D SET ARG\n    PRINTLN(\"MSG\") // LOG\n    RETURN D.LOG\n";
    assert_eq!(unused_lines(source), [1, 2, 3, 4]);
}

#[test]
fn a_parameter_does_not_hide_an_import_in_another_function() {
    let source = "IMPORT LIB\nIMPORT ITEM\nIMPORT RESULT\nIMPORT BOX\n\
                  FUNC FIRST(LIB: ITEM): RESULT\n    RETURN LIB\n\
                  FUNC SECOND()\n    RETURN BOX { NAME: LIB.VALUE }\n";
    assert!(unused_lines(source).is_empty());
}

#[test]
fn the_initializer_sees_the_outer_name_but_the_lambda_parameter_is_local() {
    let source =
        "IMPORT F\nIMPORT ARG\nIMPORT USE\nLET F SET F.VALUE\nLET G SET fn(ARG) => USE(ARG)\n";
    assert_eq!(unused_lines(source), [2]);
}

#[test]
fn module_definitions_hide_imports_even_before_the_definition() {
    let source = "IMPORT RUN\nIMPORT ITEM\nFUNC MAIN()\n    RETURN RUN(ITEM { ID: 1 })\n\
                  FUNC RUN(X)\n    RETURN X\nTYPE ITEM STRUCT:\n    ID: int\n";
    assert_eq!(unused_lines(source), [1, 2]);
}

#[test]
fn nested_blocks_keep_separate_bindings() {
    let source = concat!(
        "IMPORT LOG\nIMPORT OTHER\n",
        "FUNC MAIN(FLAG)\n",
        "    IF FLAG:\n",
        "        LET LOG SET 0\n",
        "        PRINTLN(LOG)\n",
        "    ELSE:\n",
        "        PRINTLN(LOG.VALUE)\n",
    );
    assert_eq!(unused_lines(source), [2]);
}

#[test]
fn declarations_reference_types_but_field_names_are_not_import_uses() {
    let source = "IMPORT ID\nIMPORT KEY\nIMPORT ERR\nIMPORT DISPLAY\nIMPORT VALUE\nIMPORT LOG\n\
                  TYPE ITEM STRUCT:\n    ID: KEY\n\
                  TYPE RESULT UNION:\n    FAILURE { VALUE: ERR }\n\
                  IMPL DISPLAY FOR ITEM:\n    FUNC SHOW()\n        LOG()\n";
    assert_eq!(unused_lines(source), [1, 5]);
}
