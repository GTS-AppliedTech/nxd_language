use crate::diagnostics::errors::SemanticError;

pub fn check_type(expected: &str, actual: &str) -> Result<(), SemanticError> {
    if expected == "any" || actual == "any" {
        return Ok(());
    }
    if expected == actual {
        return Ok(());
    }
    // primitive mismatch
    if is_primitive(expected) && is_primitive(actual) {
        return Err(SemanticError::TypeMismatch {
            expected: expected.to_string(),
            actual: actual.to_string(),
            span: None,
        });
    }

    // TODO: generic resolution gh Issue #1
    // TODO: trait-based type compatibility gh Issue #1

    Err(SemanticError::TypeMismatch {
        expected: expected.to_string(),
        actual: actual.to_string(),
        span: None,
    })
}

pub fn task_type(inner: &str) -> String {
    format!("Task[{}]", inner)
}

pub fn unwrap_task_type(ty: &str) -> Option<String> {
    ty.strip_prefix("Task[")
        .and_then(|inner| inner.strip_suffix(']'))
        .map(|inner| inner.to_string())
}

pub fn unwrap_awaitable_type(ty: &str) -> Option<String> {
    unwrap_task_type(ty)
        .or_else(|| unwrap_process_handle_type(ty))
        .or_else(|| unwrap_receive_operation_type(ty))
}

pub fn receive_operation_type(inner: &str) -> String {
    format!("ReceiveOperation[{}]", inner)
}

pub fn unwrap_receive_operation_type(ty: &str) -> Option<String> {
    ty.strip_prefix("ReceiveOperation[")
        .and_then(|inner| inner.strip_suffix(']'))
        .map(|inner| inner.to_string())
}

pub fn process_handle_type(inner: &str) -> String {
    format!("ProcessHandle[{}]", inner)
}

pub fn unwrap_process_handle_type(ty: &str) -> Option<String> {
    ty.strip_prefix("ProcessHandle[")
        .and_then(|inner| inner.strip_suffix(']'))
        .map(|inner| inner.to_string())
}

fn is_primitive(t: &str) -> bool {
    matches!(t, "int" | "float" | "string" | "bool" | "none")
}

pub fn channel_type(inner: &str) -> String {
    format!("Channel<{}>", inner)
}

pub fn unwrap_channel_type(ty: &str) -> Option<String> {
    ty.strip_prefix("Channel<")
        .and_then(|value| value.strip_suffix('>'))
        .map(|value| value.to_string())
}

pub fn is_numeric_type(ty: &str) -> bool {
    matches!(ty, "int" | "float")
}

pub fn arithmetic_result_type(
    operator: &str,
    left: &str,
    right: &str,
) -> Result<String, SemanticError> {
    let left_numeric = matches!(left, "int" | "float");
    let right_numeric = matches!(right, "int" | "float");

    if !left_numeric || !right_numeric {
        return Err(SemanticError::TypeMismatch {
            expected: left.to_string(),
            actual: right.to_string(),
            span: None,
        });
    }

    let result_type = match operator {
        "ADD" | "SUB" | "MUL" => {
            if left == "int" && right == "int" {
                "int"
            } else {
                "float"
            }
        }

        "DIV" | "MOD" => "float",

        _ => {
            return Err(SemanticError::UnsupportedBinaryOperator {
                operator: operator.to_string(),
                operand_type: left.to_string(),
                line: 1,
                column: 1,
                end_line: 1,
                end_column: 2,
            });
        }
    };

    Ok(result_type.to_string())
}

#[cfg(test)]
#[path = "types_tests.rs"]
mod tests;
