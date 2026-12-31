use crate::diagnostics::errors::SemanticError;

pub enum OwnershipOp {
    Move,
    Clone,
    Borrow,
}

pub fn check_ownership(op: OwnershipOp, _ty: &str) -> Result<(), SemanticError> {
    match op {
        OwnershipOp::Move => Ok(()),   // MOVE always allowed
        OwnershipOp::Clone => Ok(()),  // TODO: forbid clone on non-cloneable types gh Issue #4
        OwnershipOp::Borrow => Ok(()), // BORROW always allowed for now
    }
}
