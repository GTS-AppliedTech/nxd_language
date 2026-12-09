use std::collections::HashMap;

use crate::diagnostics::span::SourceSpan;

#[derive(Clone, Debug)]
pub struct ToolingSymbol {
    pub ty: String,
    pub span: SourceSpan,
}

#[derive(Clone, Debug)]
pub struct ScopedToolingSymbol {
    pub name: String,
    pub ty: String,
    pub span: SourceSpan,
    pub scope_id: usize,
}

#[derive(Clone, Debug)]
pub struct ToolingScope {
    pub id: usize,
    pub parent_id: usize,
    pub start_line: u32,
    pub end_line: u32,
}
#[derive(Clone, Debug)]
pub struct ToolingMember {
    pub object_type: String,
    pub member: String,
    pub ty: String,
    pub span: SourceSpan,
}

#[derive(Clone, Debug)]
pub struct FunctionToolingInfo {
    pub span: SourceSpan,
    pub params: Vec<String>,
    pub return_type: String,
    pub is_async: bool,
    pub variables: HashMap<String, ToolingSymbol>,
    pub constants: HashMap<String, ToolingSymbol>,
    pub members: Vec<ToolingMember>,
    pub scoped_variables: Vec<ScopedToolingSymbol>,
    pub scoped_constants: Vec<ScopedToolingSymbol>,
}
#[derive(Clone, Debug, Default)]
pub struct ToolingAnalysis {
    pub functions: HashMap<String, FunctionToolingInfo>,
    pub types: HashMap<String, HashMap<String, String>>,
    pub scope_parents: HashMap<usize, usize>,
    pub scopes: Vec<ToolingScope>,
}
