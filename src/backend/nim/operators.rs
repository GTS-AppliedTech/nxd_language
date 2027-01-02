use crate::ir::nodes::{IRBinaryOp, IRUnaryOp};

pub fn emit_binary_op(op: &IRBinaryOp) -> String {
    let left = crate::backend::nim::statements::emit_expr(&op.left);
    let right = crate::backend::nim::statements::emit_expr(&op.right);
    let op_str = map_binary_op(&op.kind);

    format!("{} {} ({})", left, op_str, right)
}

pub fn emit_unary_op(op: &IRUnaryOp) -> String {
    let expr = crate::backend::nim::statements::emit_expr(&op.expr);

    if op.kind == "BORROW" {
        return emit_borrow(&expr);
    }

    let op_str = map_unary_op(&op.kind);

    if op.kind == "NEG" {
        return format!("-({})", expr);
    }

    format!("{} {}", op_str, expr)
}

fn map_binary_op(kind: &str) -> &str {
    match kind {
        "ADD" => "+",
        "SUB" => "-",
        "MUL" => "*",
        "DIV" => "/",
        "MOD" => "mod",
        "EQ" => "==",
        "NEQ" => "!=",
        "GT" => ">",
        "LT" => "<",
        "GTE" => ">=",
        "LTE" => "<=",
        "AND" => "and",
        "OR" => "or",
        _ => kind, // fallback
    }
}

fn map_unary_op(kind: &str) -> &str {
    match kind {
        "NOT" => "not",
        "NEG" => "-",
        _ => kind,
    }
}

// Ownership / pipeline helpers

pub fn emit_borrow(expr: &str) -> String {
    // BORROW as reference semantics
    expr.to_string()
}

pub fn emit_pipeline(value: &str, func: &str) -> String {
    format!("{}({})", func.to_lowercase(), value)
}
