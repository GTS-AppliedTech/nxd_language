use crate::diagnostics::errors::SemanticError;
use crate::ir::nodes::IRMatchArm;

pub fn validate_match_arms(_arms: &Vec<IRMatchArm>) -> Result<(), SemanticError> {
    // TODO: exhaustiveness checking gh Issue #2
    // TODO: variant correctness gh Issue #2
    // TODO: type compatibility gh Issue #2
    Ok(())
}
