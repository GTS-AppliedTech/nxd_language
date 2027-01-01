use crate::diagnostics::types::WarningDiagnostic;
use crate::frontend::ast::nodes::*;
use std::collections::HashSet;

// An alias replaces the local name. Otherwise both IO and STD.IO can refer to STD.IO.
fn names(import: &AstImport) -> impl Iterator<Item = &str> {
    let path = import.alias.as_deref().unwrap_or(&import.path);
    std::iter::once(path).chain(path.rsplit_once('.').map(|(_, name)| name))
}

pub fn find_unused_imports(module: &AstModule) -> Vec<WarningDiagnostic> {
    if module.imports.is_empty() {
        return Vec::new();
    }

    let mut usage = ImportUsage {
        unused: module.imports.iter().flat_map(names).collect(),
        // Module definitions are visible even before their declaration.
        locals: module
            .body
            .iter()
            .filter_map(|node| match node {
                AstNode::Function(f) => Some(f.name.as_str()),
                AstNode::Struct(s) => Some(s.name.as_str()),
                AstNode::Enum(e) => Some(e.name.as_str()),
                AstNode::Union(u) => Some(u.name.as_str()),
                AstNode::Trait(t) => Some(t.name.as_str()),
                AstNode::Statement(_) | AstNode::Impl(_) => None,
            })
            .collect(),
    };
    for node in &module.body {
        usage.node(node);
    }

    module
        .imports
        .iter()
        .filter(|import| names(import).all(|name| usage.unused.contains(name)))
        .map(|import| {
            let mut name = import.path.clone();
            if let Some(alias) = &import.alias {
                name.push_str(" AS ");
                name.push_str(alias);
            }
            WarningDiagnostic::new(
                "NXD-W2004",
                format!("NXD-W2004: IMPORT '{name}' declared but never used."),
                import.span.clone(),
            )
        })
        .collect()
}

struct ImportUsage<'a> {
    unused: HashSet<&'a str>,
    locals: Vec<&'a str>,
}

impl<'a> ImportUsage<'a> {
    fn reference(&mut self, name: &str) {
        if self.unused.contains(name) && !self.locals.contains(&name) {
            self.unused.remove(name);
        }
    }

    fn node(&mut self, node: &'a AstNode) {
        match node {
            AstNode::Statement(stmt) => self.statement(stmt),
            AstNode::Function(func) => self.function(func),
            AstNode::Impl(implementation) => {
                self.reference(&implementation.trait_name);
                self.reference(&implementation.target_type);
                for method in &implementation.methods {
                    self.function(method);
                }
            }
            AstNode::Trait(decl) => {
                for method in &decl.methods {
                    self.signature(&method.params, method.return_type.as_deref());
                }
            }
            AstNode::Struct(decl) => self.fields(&decl.fields),
            AstNode::Union(decl) => {
                for variant in &decl.variants {
                    self.fields(&variant.fields);
                }
            }
            AstNode::Enum(_) => {}
        }
    }

    fn fields(&mut self, fields: &[AstField]) {
        for field in fields {
            self.reference(&field.ty);
        }
    }

    fn signature(&mut self, params: &[AstParam], result: Option<&str>) {
        for param in params {
            self.reference(&param.ty);
        }
        if let Some(ty) = result {
            self.reference(ty);
        }
    }

    fn function(&mut self, function: &'a AstFunction) {
        self.signature(&function.params, function.return_type.as_deref());
        let outer = self.locals.len();
        self.locals
            .extend(function.params.iter().map(|param| param.name.as_str()));
        self.block(&function.body);
        self.locals.truncate(outer);
    }

    fn block(&mut self, statements: &'a [AstStatement]) {
        let outer = self.locals.len();
        for stmt in statements {
            self.statement(stmt);
        }
        self.locals.truncate(outer);
    }

    fn statement(&mut self, statement: &'a AstStatement) {
        match statement {
            AstStatement::Let(s) => {
                self.expression(&s.value);
                self.locals.push(&s.name);
            }
            AstStatement::Const(s) => {
                self.expression(&s.value);
                self.locals.push(&s.name);
            }
            AstStatement::Return(s) => self.expression(&s.value),
            AstStatement::Expr(expr) => self.expression(expr),
            AstStatement::Move(s) => {
                self.expression(&s.source);
                self.expression(&s.target);
            }
            AstStatement::Clone(s) => {
                self.expression(&s.source);
                self.expression(&s.target);
            }
            AstStatement::If(s) => {
                self.expression(&s.condition);
                self.block(&s.then_branch);
                self.block(&s.else_branch);
            }
            AstStatement::Loop(s) => self.block(&s.body),
            AstStatement::Try(s) => {
                self.block(&s.try_body);
                self.block(&s.catch_body);
                self.block(&s.finally_body);
            }
            AstStatement::Match(s) => {
                self.expression(&s.scrutinee);
                for arm in &s.arms {
                    self.reference(arm.pattern.as_str());
                    self.block(&arm.body);
                }
                if let Some(otherwise) = &s.otherwise {
                    self.block(otherwise);
                }
            }
        }
    }

    // Visit only prefixes rooted at the receiver. A field named IO on an
    // unrelated value does not use an import named IO.
    fn member(&mut self, access: &'a AstMemberAccess) {
        let mut parts = vec![access.member.as_str()];
        let mut root = access.object.as_ref();
        while let AstExpr::MemberAccess(parent) = root {
            parts.push(&parent.member);
            root = &parent.object;
        }
        let AstExpr::Var(var) = root else {
            self.expression(root);
            return;
        };
        if self.locals.contains(&var.name.as_str()) {
            return;
        }
        let mut path = var.name.clone();
        self.unused.remove(path.as_str());
        for segment in parts.into_iter().rev() {
            path.push('.');
            path.push_str(segment);
            self.unused.remove(path.as_str());
        }
    }

    fn expression(&mut self, expr: &'a AstExpr) {
        match expr {
            AstExpr::Var(var) => self.reference(&var.name),
            AstExpr::MemberAccess(access) => self.member(access),
            AstExpr::Binary(binary) => {
                self.expression(&binary.left);
                self.expression(&binary.right);
            }
            AstExpr::Unary(unary) => self.expression(&unary.expr),
            AstExpr::Call(call) => {
                self.reference(&call.func);
                for arg in &call.args {
                    self.expression(arg);
                }
            }
            AstExpr::Pipeline(pipe) => {
                self.expression(&pipe.value);
                self.reference(&pipe.func);
            }
            AstExpr::ObjectInit(object) => {
                self.reference(&object.type_name);
                for value in object.fields.values() {
                    self.expression(value);
                }
            }
            AstExpr::Literal(AstLiteral::List(items)) => {
                for item in items {
                    self.expression(item);
                }
            }
            AstExpr::Literal(AstLiteral::Map(entries)) => {
                for value in entries.values() {
                    self.expression(value);
                }
            }
            AstExpr::Literal(AstLiteral::Lambda { params, body }) => {
                let outer = self.locals.len();
                self.locals.extend(params.iter().map(String::as_str));
                self.expression(body);
                self.locals.truncate(outer);
            }
            AstExpr::Literal(_) => {}
        }
    }
}
