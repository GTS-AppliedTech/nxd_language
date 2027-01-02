use crate::diagnostics::span::SourceSpan;

#[derive(Debug)]
pub enum SemanticError {
    TypeMismatch {
        expected: String,
        actual: String,
        span: Option<SourceSpan>,
    },

    UnsupportedBinaryOperator {
        operator: String,
        operand_type: String,
        line: u32,
        column: u32,
        end_line: u32,
        end_column: u32,
    },

    UnsupportedUnaryOperator {
        operator: String,
        operand_type: String,
        span: Option<SourceSpan>,
    },

    UndefinedSymbol {
        name: String,
        line: u32,
        column: u32,
        end_line: u32,
        end_column: u32,
    },

    TraitNotImplemented {
        trait_name: String,
        ty: String,
    },

    CastFailure {
        from: String,
        to: String,
        reason: String,
    },
    InvalidAsyncUsage {
        violation: AsyncViolation,
    },
    UseAfterMove {
        name: String,
        line: u32,
        column: u32,
        end_line: u32,
        end_column: u32,
    },
    InvalidMatchVariant {
        variant: String,
        type_name: String,
        span: SourceSpan,
    },
    IncompatibleMatchPattern {
        expected: String,
        actual: String,
        span: SourceSpan,
    },
}

#[derive(Debug)]
pub enum AsyncViolation {
    AwaitOutsideAsync,     // S3005-01
    AwaitNonAwaitable,     // S3005-02
    InvalidSpawnTarget,    // S3005-03
    InvalidSendTarget,     // S3005-04
    InvalidRecvSource,     // S3005-05
    AsyncContextViolation, // S3005-06
    InvalidPingTarget,     // S3005-07
    InvalidEscTarget,      // S3005-08
    InvalidTimeoutTarget,  // S3005-09
    InvalidSyncTarget,     // S3005-10
    InvalidChannelDecl,    // S3005-11
    InvalidTaskTarget,     // S3005-12
}

impl AsyncViolation {
    pub fn code(&self) -> &'static str {
        match self {
            AsyncViolation::AwaitOutsideAsync => "NXD-S3005-01",

            AsyncViolation::AwaitNonAwaitable => "NXD-S3005-02",

            AsyncViolation::InvalidSpawnTarget => "NXD-S3005-03",

            AsyncViolation::InvalidSendTarget => "NXD-S3005-04",

            AsyncViolation::InvalidRecvSource => "NXD-S3005-05",

            AsyncViolation::AsyncContextViolation => "NXD-S3005-06",

            AsyncViolation::InvalidPingTarget => "NXD-S3005-07",

            AsyncViolation::InvalidEscTarget => "NXD-S3005-08",

            AsyncViolation::InvalidTimeoutTarget => "NXD-S3005-09",

            AsyncViolation::InvalidSyncTarget => "NXD-S3005-10",

            AsyncViolation::InvalidChannelDecl => "NXD-S3005-11",

            AsyncViolation::InvalidTaskTarget => "NXD-S3005-12",
        }
    }

    pub fn message(&self) -> &'static str {
        match self {
            AsyncViolation::AwaitOutsideAsync => "AWAIT may only be used inside an ASYNC FUNC",

            AsyncViolation::AwaitNonAwaitable => "Cannot AWAIT non-awaitable expression",

            AsyncViolation::InvalidSpawnTarget => "SPAWN requires callable async target",

            AsyncViolation::InvalidSendTarget => "SEND target is not a channel",

            AsyncViolation::InvalidRecvSource => "RECV source is not a channel",

            AsyncViolation::AsyncContextViolation => {
                "An async operation may only be used inside an ASYNC FUNC"
            }

            AsyncViolation::InvalidPingTarget => "PING target is not a ProcessHandle",

            AsyncViolation::InvalidEscTarget => "Invalid ESC target",

            AsyncViolation::InvalidTimeoutTarget => "Invalid TIMEOUT target",

            AsyncViolation::InvalidSyncTarget => "Invalid SYNC target",

            AsyncViolation::InvalidChannelDecl => "Invalid CHANNEL declaration",

            AsyncViolation::InvalidTaskTarget => "Invalid TASK target",
        }
    }
}
impl SemanticError {
    pub fn code(&self) -> &'static str {
        match self {
            SemanticError::UndefinedSymbol { .. } => "NXD-S3001",

            SemanticError::TypeMismatch { .. } => "NXD-S3002-01",

            SemanticError::UnsupportedBinaryOperator { .. } => "NXD-S3002-02",

            SemanticError::UnsupportedUnaryOperator { .. } => "NXD-S3002-03",

            // ==================================================
            // ========== S3003 exists but generic constraints ==
            // ========== are not implemented yet. ==============
            // ==================================================
            SemanticError::TraitNotImplemented { .. } => "NXD-S3003",

            SemanticError::CastFailure { .. } => "NXD-S3004",

            SemanticError::InvalidAsyncUsage { .. } => "NXD-S3005",

            SemanticError::UseAfterMove { .. } => "NXD-S3008",

            SemanticError::InvalidMatchVariant { .. } => "NXD-S3009-01",

            SemanticError::IncompatibleMatchPattern { .. } => "NXD-S3009-03",
        }
    }

    pub fn line(&self) -> u32 {
        match self {
            SemanticError::UndefinedSymbol { line, .. }
            | SemanticError::UnsupportedBinaryOperator { line, .. } => *line,

            SemanticError::TypeMismatch {
                span: Some(span), ..
            }
            | SemanticError::UnsupportedUnaryOperator {
                span: Some(span), ..
            }
            | SemanticError::InvalidMatchVariant { span, .. } => span.line,
            SemanticError::IncompatibleMatchPattern { span, .. } => span.line,

            _ => 1,
        }
    }

    pub fn column(&self) -> u32 {
        match self {
            SemanticError::UndefinedSymbol { column, .. }
            | SemanticError::UnsupportedBinaryOperator { column, .. } => *column,

            SemanticError::TypeMismatch {
                span: Some(span), ..
            }
            | SemanticError::UnsupportedUnaryOperator {
                span: Some(span), ..
            }
            | SemanticError::InvalidMatchVariant { span, .. } => span.column,
            SemanticError::IncompatibleMatchPattern { span, .. } => span.column,

            _ => 1,
        }
    }

    pub fn end_line(&self) -> u32 {
        match self {
            SemanticError::UndefinedSymbol { end_line, .. }
            | SemanticError::UnsupportedBinaryOperator { end_line, .. } => *end_line,

            SemanticError::TypeMismatch {
                span: Some(span), ..
            }
            | SemanticError::UnsupportedUnaryOperator {
                span: Some(span), ..
            }
            | SemanticError::InvalidMatchVariant { span, .. } => span.end_line,
            SemanticError::IncompatibleMatchPattern { span, .. } => span.end_line,

            _ => 1,
        }
    }

    pub fn end_column(&self) -> u32 {
        match self {
            SemanticError::UndefinedSymbol { end_column, .. }
            | SemanticError::UnsupportedBinaryOperator { end_column, .. } => *end_column,

            SemanticError::TypeMismatch {
                span: Some(span), ..
            }
            | SemanticError::UnsupportedUnaryOperator {
                span: Some(span), ..
            }
            | SemanticError::InvalidMatchVariant { span, .. } => span.end_column,
            SemanticError::IncompatibleMatchPattern { span, .. } => span.end_column,

            _ => 1,
        }
    }

    pub fn message(&self) -> String {
        match self {
            SemanticError::UndefinedSymbol { name, .. } => {
                format!("NXD-S3001: Undefined symbol '{}'", name)
            }

            SemanticError::TypeMismatch {
                expected, actual, ..
            } => {
                format!(
                    "NXD-S3002-01: Type mismatch (expected {}, got {})",
                    expected, actual
                )
            }

            SemanticError::UnsupportedBinaryOperator {
                operator,
                operand_type,
                ..
            } => {
                format!(
                    "NXD-S3002-02: Operator '{}' does not support operands of type '{}'",
                    operator, operand_type
                )
            }
            SemanticError::UnsupportedUnaryOperator {
                operator,
                operand_type,
                ..
            } => {
                format!(
                    "NXD-S3002-03: Unary operator '{}' does not support operand type '{}'",
                    operator, operand_type
                )
            }
            SemanticError::TraitNotImplemented { trait_name, ty } => {
                format!(
                    "NXD-S3003: Trait '{}' not implemented for '{}'",
                    trait_name, ty
                )
            }

            SemanticError::CastFailure { from, to, reason } => {
                format!(
                    "NXD-S3004: Invalid cast from '{}' to '{}': {}",
                    from, to, reason
                )
            }

            SemanticError::InvalidAsyncUsage { violation } => {
                format!("{}: {}", violation.code(), violation.message(),)
            }

            SemanticError::UseAfterMove { name, .. } => {
                format!("NXD-S3008: Cannot use '{}' after it has been moved", name)
            }

            SemanticError::InvalidMatchVariant {
                variant, type_name, ..
            } => {
                format!(
                    "NXD-S3009-01: Variant '{}' does not exist in type '{}'",
                    variant, type_name
                )
            }

            SemanticError::IncompatibleMatchPattern {
                expected, actual, ..
            } => {
                format!(
                    "NXD-S3009-03: MATCH pattern type '{}' is incompatible with scrutinee type '{}'",
                    actual, expected
                )
            }
        }
    }
}
