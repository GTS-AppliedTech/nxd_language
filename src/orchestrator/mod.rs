pub mod pipeline;

pub use pipeline::{
    compile_from_ir, definition_from_ir, semantic_diagnostics_from_ir, tooling_analysis_from_ir,
    tooling_analysis_partial_from_ir,
};
