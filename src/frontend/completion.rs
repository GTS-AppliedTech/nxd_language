use crate::diagnostics::parser::parse_with_diagnostics;
use crate::diagnostics::validation::build_ir;
use crate::frontend::ast::nodes::{AstExpr, AstNode, AstStatement};
use crate::frontend::lexer::scanner::lex;
use crate::frontend::lexer::token_kind::{TOKEN_SPEC, TokenKind};
use crate::orchestrator::tooling_analysis_from_ir;
use crate::semantic::tooling::ToolingAnalysis;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionCompletion {
    pub name: String,
    pub params: Vec<String>,
    pub return_type: String,
    pub is_async: bool,
}

pub fn function_completion_words(
    source: &str,
    line: u32,
    column: u32,
) -> Option<Vec<FunctionCompletion>> {
    let source_line = source.lines().nth(line.saturating_sub(1) as usize)?;

    let cursor = column.saturating_sub(1) as usize;

    let cursor_byte_offset: usize = source
        .lines()
        .take(line.saturating_sub(1) as usize)
        .map(|line| line.len() + 1)
        .sum::<usize>()
        + source_line
            .chars()
            .take(cursor)
            .map(char::len_utf8)
            .sum::<usize>();

    let mut completion_source = source.to_string();

    let line_prefix: String = source_line.chars().take(cursor).collect();

    let partial_identifier_length = line_prefix
        .chars()
        .rev()
        .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
        .map(char::len_utf8)
        .sum::<usize>();

    if partial_identifier_length > 0 {
        let partial_identifier_start = cursor_byte_offset.checked_sub(partial_identifier_length)?;

        completion_source.replace_range(partial_identifier_start..cursor_byte_offset, "0");
    } else {
        completion_source.insert_str(cursor_byte_offset, "0");
    }

    let (module, ast_types, functions, _) = parse_with_diagnostics(&completion_source).ok()?;

    let ir_root = build_ir(&module, &ast_types, &functions);

    let tooling = tooling_analysis_from_ir(&ir_root).ok()?;

    let mut completions: Vec<FunctionCompletion> = tooling
        .functions
        .iter()
        .map(|(name, function)| FunctionCompletion {
            name: name.clone(),
            params: function.params.clone(),
            return_type: function.return_type.clone(),
            is_async: function.is_async,
        })
        .collect();

    completions.sort_by(|left, right| left.name.cmp(&right.name));

    Some(completions)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LanguageCompletionKind {
    Keyword,
    Operator,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanguageCompletion {
    pub name: String,
    pub kind: LanguageCompletionKind,
}

pub fn completion_words() -> Vec<LanguageCompletion> {
    let mut words = Vec::new();

    for rule in TOKEN_SPEC {
        let kind = match rule.kind {
            TokenKind::Keyword => LanguageCompletionKind::Keyword,
            TokenKind::Op => LanguageCompletionKind::Operator,
            _ => continue,
        };

        words.extend(rule.pattern.split('|').map(|name| LanguageCompletion {
            name: name.to_string(),
            kind: kind.clone(),
        }));
    }

    words.push(LanguageCompletion {
        name: "PRINTLN".to_string(),
        kind: LanguageCompletionKind::Keyword,
    });

    words
}

fn member_target_at_position(source: &str, line: u32, column: u32) -> Option<String> {
    let source_line = source.lines().nth(line.saturating_sub(1) as usize)?;

    let cursor = column.saturating_sub(1) as usize;

    let prefix: String = source_line.chars().take(cursor).collect();

    let prefix = prefix.trim_end();

    let target = prefix.strip_suffix('.')?;

    let target = target
        .chars()
        .rev()
        .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
        .collect::<String>()
        .chars()
        .rev()
        .collect::<String>();

    if target.is_empty() {
        None
    } else {
        Some(target)
    }
}

fn object_initializer_type_at_position(source: &str, line: u32, column: u32) -> Option<String> {
    let cursor_offset: usize = source
        .lines()
        .take(line.saturating_sub(1) as usize)
        .map(|line| line.len() + 1)
        .sum::<usize>()
        + source
            .lines()
            .nth(line.saturating_sub(1) as usize)?
            .chars()
            .take(column.saturating_sub(1) as usize)
            .map(char::len_utf8)
            .sum::<usize>();

    let before_cursor = &source[..cursor_offset];

    let open_brace = before_cursor.rfind('{')?;

    let prefix = before_cursor[..open_brace].trim_end();

    let type_name = prefix
        .chars()
        .rev()
        .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
        .collect::<String>()
        .chars()
        .rev()
        .collect::<String>();

    if type_name.is_empty() {
        None
    } else {
        Some(type_name)
    }
}

fn object_initializer_fields(
    functions: &[crate::frontend::ast::nodes::AstFunction],
    type_name: &str,
) -> Option<Vec<String>> {
    for function in functions {
        for statement in &function.body {
            let value = match statement {
                AstStatement::Let(stmt) => &stmt.value,
                AstStatement::Const(stmt) => &stmt.value,
                _ => continue,
            };

            let AstExpr::ObjectInit(init) = value else {
                continue;
            };

            if init.type_name != type_name {
                continue;
            }

            let mut fields: Vec<String> = init.fields.keys().cloned().collect();

            fields.sort();

            return Some(fields);
        }
    }

    None
}

pub fn object_initializer_completion_words(
    source: &str,
    line: u32,
    column: u32,
) -> Option<Vec<String>> {
    let type_name = object_initializer_type_at_position(source, line, column)?;

    let source_line = source.lines().nth(line.saturating_sub(1) as usize)?;

    let cursor = column.saturating_sub(1) as usize;

    let cursor_byte_offset: usize = source
        .lines()
        .take(line.saturating_sub(1) as usize)
        .map(|line| line.len() + 1)
        .sum::<usize>()
        + source_line
            .chars()
            .take(cursor)
            .map(char::len_utf8)
            .sum::<usize>();

    let mut completion_source = source.to_string();

    let line_prefix: String = source_line.chars().take(cursor).collect();

    let partial_field_length = line_prefix
        .chars()
        .rev()
        .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
        .map(char::len_utf8)
        .sum::<usize>();

    if partial_field_length > 0 {
        let partial_field_start = cursor_byte_offset.checked_sub(partial_field_length)?;

        completion_source.replace_range(partial_field_start..cursor_byte_offset, "");
    }

    let (_, ast_types, functions, _) = parse_with_diagnostics(&completion_source).ok()?;

    let present_fields = object_initializer_fields(&functions, &type_name)?;

    let struct_decl = ast_types.iter().find_map(|node| {
        let AstNode::Struct(struct_decl) = node else {
            return None;
        };

        if struct_decl.name == type_name {
            Some(struct_decl)
        } else {
            None
        }
    })?;

    let mut remaining: Vec<String> = struct_decl
        .fields
        .iter()
        .map(|field| field.name.clone())
        .filter(|field| !present_fields.contains(field))
        .collect();

    remaining.sort();

    Some(remaining)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScopeCompletionKind {
    Parameter,
    Variable,
    Constant,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeCompletion {
    pub name: String,
    pub ty: String,
    pub kind: ScopeCompletionKind,
}

pub(crate) fn active_tooling_scope(tooling: &ToolingAnalysis, line: u32) -> Option<usize> {
    tooling
        .scopes
        .iter()
        .filter(|scope| line >= scope.start_line && line <= scope.end_line)
        .min_by_key(|scope| scope.end_line.saturating_sub(scope.start_line))
        .map(|scope| scope.id)
}

pub(crate) fn resolve_tooling_symbol_at_position(
    tooling: &ToolingAnalysis,
    name: &str,
    line: u32,
) -> Option<(String, bool)> {
    let active_scope = active_tooling_scope(tooling, line)?;

    let mut scope_id = Some(active_scope);

    while let Some(current_id) = scope_id {
        for function in tooling.functions.values() {
            for symbol in &function.scoped_variables {
                if symbol.scope_id == current_id && symbol.name == name && symbol.span.line <= line
                {
                    return Some((symbol.ty.clone(), false));
                }
            }

            for symbol in &function.scoped_constants {
                if symbol.scope_id == current_id && symbol.name == name && symbol.span.line <= line
                {
                    return Some((symbol.ty.clone(), true));
                }
            }
        }

        scope_id = tooling.scope_parents.get(&current_id).copied();
    }

    None
}

pub fn scope_completion_words(
    source: &str,
    line: u32,
    column: u32,
) -> Option<Vec<ScopeCompletion>> {
    let source_line = source.lines().nth(line.saturating_sub(1) as usize)?;

    let cursor = column.saturating_sub(1) as usize;

    let cursor_byte_offset: usize = source
        .lines()
        .take(line.saturating_sub(1) as usize)
        .map(|line| line.len() + 1)
        .sum::<usize>()
        + source_line
            .chars()
            .take(cursor)
            .map(char::len_utf8)
            .sum::<usize>();

    let mut completion_source = source.to_string();

    let call_argument_context = call_argument_at_position(source, line, column);

    let line_prefix: String = source_line.chars().take(cursor).collect();

    let partial_identifier_length = line_prefix
        .chars()
        .rev()
        .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
        .map(char::len_utf8)
        .sum::<usize>();

    if call_argument_context.is_some() {
        let line_index = line.saturating_sub(1) as usize;

        let line_start: usize = source
            .lines()
            .take(line_index)
            .map(|line| line.len() + 1)
            .sum();

        let line_end = line_start + source_line.len();

        let indentation: String = source_line
            .chars()
            .take_while(|character| character.is_whitespace())
            .collect();

        completion_source.replace_range(line_start..line_end, &format!("{}0", indentation));
    } else {
        let binary_placeholder =
            binary_left_target_at_position(source, line, column).map(|(left, _)| left);

        let placeholder = binary_placeholder.as_deref().unwrap_or("0");

        if partial_identifier_length > 0 {
            let partial_identifier_start =
                cursor_byte_offset.checked_sub(partial_identifier_length)?;

            completion_source
                .replace_range(partial_identifier_start..cursor_byte_offset, placeholder);
        } else if operator_expected_at_position(source, line, column) {
            // A complete operand precedes the cursor.
            // Preserve it instead of appending an invalid placeholder.
        } else {
            completion_source.insert_str(cursor_byte_offset, placeholder);
        }
    }

    let (module, ast_types, functions, _) = parse_with_diagnostics(&completion_source).ok()?;

    let ir_root = build_ir(&module, &ast_types, &functions);

    let tooling = tooling_analysis_from_ir(&ir_root).ok()?;

    let (function_name, function_tooling) = tooling
        .functions
        .iter()
        .find(|(_, function)| line >= function.span.line && line <= function.span.end_line)?;

    let active_scope = active_tooling_scope(&tooling, line)?;

    eprintln!("Active scope: {active_scope}");
    eprintln!("Recorded scopes: {:?}", tooling.scopes);
    eprintln!("Scoped constants: {:?}", function_tooling.scoped_constants);

    let mut visible_scope_ids = Vec::new();
    let mut current_scope = Some(active_scope);

    while let Some(scope_id) = current_scope {
        visible_scope_ids.push(scope_id);
        current_scope = tooling.scope_parents.get(&scope_id).copied();
    }

    let mut words = Vec::new();

    if let Some(function) = functions
        .iter()
        .find(|function| function.name == *function_name)
    {
        words.extend(function.params.iter().map(|param| ScopeCompletion {
            name: param.name.clone(),
            ty: param.ty.clone(),
            kind: ScopeCompletionKind::Parameter,
        }));
    }

    for scope_id in &visible_scope_ids {
        for symbol in &function_tooling.scoped_variables {
            if symbol.scope_id != *scope_id || symbol.span.line >= line {
                continue;
            }

            if words.iter().any(|item| item.name == symbol.name) {
                continue;
            }

            words.push(ScopeCompletion {
                name: symbol.name.clone(),
                ty: symbol.ty.clone(),
                kind: ScopeCompletionKind::Variable,
            });
        }
    }
    for scope_id in &visible_scope_ids {
        for symbol in &function_tooling.scoped_constants {
            if symbol.scope_id != *scope_id || symbol.span.line >= line {
                continue;
            }

            if words.iter().any(|item| item.name == symbol.name) {
                continue;
            }

            words.push(ScopeCompletion {
                name: symbol.name.clone(),
                ty: symbol.ty.clone(),
                kind: ScopeCompletionKind::Constant,
            });
        }
    }
    words.sort_by(|left, right| left.name.cmp(&right.name));

    words.dedup_by(|left, right| left.name == right.name);
    Some(words)
}

pub fn member_completion_words(source: &str, line: u32, column: u32) -> Option<Vec<String>> {
    let target = member_target_at_position(source, line, column)?;

    let mut completion_source = source.to_string();

    let source_line = source.lines().nth(line.saturating_sub(1) as usize)?;

    let cursor = column.saturating_sub(1) as usize;

    let byte_offset: usize = source
        .lines()
        .take(line.saturating_sub(1) as usize)
        .map(|line| line.len() + 1)
        .sum::<usize>()
        + source_line
            .chars()
            .take(cursor)
            .map(char::len_utf8)
            .sum::<usize>();

    if byte_offset == 0 || completion_source.as_bytes()[byte_offset - 1] != b'.' {
        return None;
    }

    completion_source.remove(byte_offset - 1);

    let (module, ast_types, functions, _) = parse_with_diagnostics(&completion_source).ok()?;

    let ir_root = build_ir(&module, &ast_types, &functions);

    let tooling = tooling_analysis_from_ir(&ir_root).ok()?;

    for function in tooling.functions.values() {
        let inside_function = line >= function.span.line && line <= function.span.end_line;

        if !inside_function {
            continue;
        }

        let symbol = function
            .variables
            .get(&target)
            .or_else(|| function.constants.get(&target))?;

        let fields = tooling.types.get(&symbol.ty)?;

        let mut words: Vec<String> = fields.keys().cloned().collect();

        words.sort();

        return Some(words);
    }

    None
}

fn binary_left_target_at_position(
    source: &str,
    line: u32,
    column: u32,
) -> Option<(String, String)> {
    let source_line = source.lines().nth(line.saturating_sub(1) as usize)?;

    let cursor = column.saturating_sub(1) as usize;

    let prefix: String = source_line.chars().take(cursor).collect();

    let argument_expression = prefix.rsplit(['(', ',']).next()?.trim();

    let parts: Vec<&str> = argument_expression.split_whitespace().collect();

    let operator_index = parts.iter().rposition(|part| {
        matches!(
            *part,
            "ADD" | "SUB" | "MUL" | "DIV" | "MOD" | "EQ" | "NEQ" | "GT" | "GTE" | "LT" | "LTE"
        )
    })?;
    if operator_index == 0 {
        return None;
    }

    let left = parts.get(operator_index - 1)?.to_string();

    let operator = parts.get(operator_index)?.to_string();

    Some((left, operator))
}

pub fn operator_expected_at_position(source: &str, line: u32, column: u32) -> bool {
    let Some(source_line) = source.lines().nth(line.saturating_sub(1) as usize) else {
        return false;
    };

    let cursor = column.saturating_sub(1) as usize;

    let prefix: String = source_line.chars().take(cursor).collect();

    if !prefix.ends_with(char::is_whitespace) {
        return false;
    }

    let argument_expression = prefix.rsplit(['(', ',']).next().unwrap_or("").trim();

    let Some(last) = argument_expression.split_whitespace().last() else {
        return false;
    };

    let is_operator = TOKEN_SPEC
        .iter()
        .filter(|rule| rule.kind == TokenKind::Op)
        .flat_map(|rule| rule.pattern.split('|'))
        .any(|operator| operator == last);

    if is_operator {
        return false;
    }

    let is_keyword = TOKEN_SPEC
        .iter()
        .filter(|rule| rule.kind == TokenKind::Keyword)
        .flat_map(|rule| rule.pattern.split('|'))
        .any(|keyword| keyword == last);

    if is_keyword {
        return false;
    }

    if argument_expression.ends_with('"') {
        if let Ok(tokens) = lex(argument_expression) {
            if let Some(token) = tokens
                .iter()
                .rev()
                .find(|token| !matches!(token.kind, TokenKind::Newline | TokenKind::Eof))
            {
                if token.kind == TokenKind::String {
                    return true;
                }
            }
        }
    }

    last.chars()
        .all(|character| character.is_ascii_alphanumeric() || character == '_' || character == '.')
}

fn scope_symbol_type(source: &str, line: u32, column: u32, name: &str) -> Option<String> {
    scope_completion_words(source, line, column)?
        .into_iter()
        .find(|item| item.name == name)
        .map(|item| item.ty)
}

pub fn operator_left_operand_type_at_position(
    source: &str,
    line: u32,
    column: u32,
) -> Option<String> {
    if !operator_expected_at_position(source, line, column) {
        return None;
    }

    let source_line = source.lines().nth(line.saturating_sub(1) as usize)?;
    let cursor = column.saturating_sub(1) as usize;
    let prefix: String = source_line.chars().take(cursor).collect();

    let tokens = lex(&prefix).ok()?;

    let operand = tokens
        .iter()
        .rev()
        .find(|token| !matches!(token.kind, TokenKind::Newline | TokenKind::Eof))?;

    match operand.kind {
        TokenKind::Number => {
            if operand.lexeme.contains('.') {
                Some("float".to_string())
            } else {
                Some("int".to_string())
            }
        }

        TokenKind::String => Some("string".to_string()),

        TokenKind::LowName if matches!(operand.lexeme.as_str(), "true" | "false") => {
            Some("bool".to_string())
        }

        TokenKind::Ident | TokenKind::LowName => {
            scope_symbol_type(source, line, column, &operand.lexeme)
        }

        _ => None,
    }
}

pub fn completion_type_compatible(expected: &str, candidate: &str) -> bool {
    expected == candidate
        || (matches!(expected, "int" | "float") && matches!(candidate, "int" | "float"))
}

pub fn expected_binary_type_at_position(source: &str, line: u32, column: u32) -> Option<String> {
    let (left, _) = binary_left_target_at_position(source, line, column)?;

    scope_symbol_type(source, line, column, &left)
}

fn call_argument_at_position(source: &str, line: u32, column: u32) -> Option<(String, usize)> {
    let source_line = source.lines().nth(line.saturating_sub(1) as usize)?;

    let cursor = column.saturating_sub(1) as usize;

    let prefix: String = source_line.chars().take(cursor).collect();

    let open_paren = prefix.rfind('(')?;

    let before_paren = prefix[..open_paren].trim_end();

    let function_name = before_paren
        .chars()
        .rev()
        .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
        .collect::<String>()
        .chars()
        .rev()
        .collect::<String>();

    if function_name.is_empty() {
        return None;
    }

    let arguments = &prefix[open_paren + 1..];

    let argument_index = arguments
        .chars()
        .filter(|character| *character == ',')
        .count();

    Some((function_name, argument_index))
}

pub fn expected_call_argument_type_at_position(
    source: &str,
    line: u32,
    column: u32,
) -> Option<String> {
    let (function_name, argument_index) = call_argument_at_position(source, line, column)?;

    let mut completion_source = source.to_string();

    let line_index = line.saturating_sub(1) as usize;

    let line_start: usize = source
        .lines()
        .take(line_index)
        .map(|line| line.len() + 1)
        .sum();

    let source_line = source.lines().nth(line_index)?;

    let line_end = line_start + source_line.len();

    completion_source.replace_range(line_start..line_end, "");

    let (_, _, functions, _) = parse_with_diagnostics(&completion_source).ok()?;

    let function = functions
        .iter()
        .find(|function| function.name == function_name)?;

    function
        .params
        .get(argument_index)
        .map(|param| param.ty.clone())
}

#[cfg(test)]
mod tests {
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

        let names: Vec<_> = completions
            .iter()
            .map(|item| item.name.as_str())
            .collect();

        assert!(names.contains(&"TOTAL"), "Missing TOTAL");
        assert!(names.contains(&"TAX"), "Missing TAX");
        assert!(names.contains(&"X"), "Missing parameter X");
        assert!(names.contains(&"Y"), "Missing parameter Y");
    }
}
