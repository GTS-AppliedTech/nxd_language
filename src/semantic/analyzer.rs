use crate::diagnostics::errors::*;
use crate::ir::nodes::*;
use crate::semantic::tooling::{
    FunctionToolingInfo, ScopedToolingSymbol, ToolingAnalysis, ToolingScope, ToolingSymbol,
};
use crate::semantic::{
    casts::{check_as_cast, check_is},
    ownership::{OwnershipOp, check_ownership},
    patterns::validate_match_arms,
    symbols::{Symbol, SymbolTable, TypeKind},
    traits::TraitRegistry,
    types::{
        arithmetic_result_type, channel_type, check_type, process_handle_type,
        receive_operation_type, task_type, unwrap_awaitable_type, unwrap_process_handle_type,
        unwrap_receive_operation_type, unwrap_task_type,
    },
};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnalysisMode {
    Strict,
    Tooling,
}

pub struct Analyzer {
    pub symbols: SymbolTable,
    pub traits: TraitRegistry,
    pub moved_symbols: HashSet<String>,
    pub tooling: ToolingAnalysis,
    pub next_scope_id: usize,
    pub active_scope_ids: Vec<usize>,
    pub scope_parents: HashMap<usize, usize>,
    pub mode: AnalysisMode,
}

impl Analyzer {
    pub fn new(traits: TraitRegistry) -> Self {
        let mut symbols = SymbolTable::new();

        symbols.define(
            "PRINTLN",
            Symbol::Func {
                name: "PRINTLN".to_string(),
                params: vec!["any".to_string()],
                ret: Some("none".to_string()),
                is_async: false,
                span: None,
            },
        );

        Self {
            symbols,
            traits,
            moved_symbols: HashSet::new(),
            tooling: ToolingAnalysis::default(),
            next_scope_id: 1,
            active_scope_ids: vec![0],
            scope_parents: HashMap::new(),
            mode: AnalysisMode::Strict,
        }
    }
    fn enter_tracked_scope(&mut self) {
        let parent_id = self.current_scope_id();
        let scope_id = self.next_scope_id;
        self.next_scope_id += 1;

        self.scope_parents.insert(scope_id, parent_id);

        self.tooling.scope_parents.insert(scope_id, parent_id);

        self.symbols.enter_scope();
        self.active_scope_ids.push(scope_id);
    }
    fn exit_tracked_scope(&mut self) {
        self.symbols.exit_scope();
        self.active_scope_ids.pop();
    }

    fn current_scope_id(&self) -> usize {
        *self.active_scope_ids.last().unwrap_or(&0)
    }

    pub fn analyze(&mut self, ir: &IRRoot) -> Result<(), SemanticError> {
        self.analyze_module(&ir.module)?;
        self.analyze_types(&ir.types)?;

        for stmt in &ir.statements {
            self.analyze_statement(stmt, false, "")?;
        }

        self.analyze_functions(&ir.functions)?;
        Ok(())
    }

    pub fn analyze_for_tooling(&mut self, ir: &IRRoot) {
        self.mode = AnalysisMode::Tooling;

        let _ = self.analyze_module(&ir.module);
        let _ = self.analyze_types(&ir.types);
        let _ = self.analyze_functions(&ir.functions);
    }

    fn analyze_module(&mut self, module: &IRModule) -> Result<(), SemanticError> {
        self.symbols.define(
            &module.name,
            Symbol::Type {
                name: module.name.clone(),
                kind: TypeKind::Module,
                fields: HashMap::new(),
                variants: Vec::new(),
            },
        );
        Ok(())
    }

    fn analyze_types(&mut self, types: &Vec<IRTypeDecl>) -> Result<(), SemanticError> {
        for t in types {
            match t {
                IRTypeDecl::Struct(s) => {
                    let fields = s
                        .fields
                        .iter()
                        .map(|field| (field.name.clone(), field.ty.clone()))
                        .collect();

                    self.symbols.define(
                        &s.name,
                        Symbol::Type {
                            name: s.name.clone(),
                            kind: TypeKind::Struct,
                            fields,
                            variants: Vec::new(),
                        },
                    );
                }
                IRTypeDecl::Enum(e) => {
                    self.symbols.define(
                        &e.name,
                        Symbol::Type {
                            name: e.name.clone(),
                            kind: TypeKind::Enum,
                            fields: HashMap::new(),
                            variants: e.variants.clone(),
                        },
                    );
                }
                IRTypeDecl::Union(u) => {
                    self.symbols.define(
                        &u.name,
                        Symbol::Type {
                            name: u.name.clone(),
                            kind: TypeKind::Union,
                            fields: HashMap::new(),
                            variants: u
                                .variants
                                .iter()
                                .map(|variant| variant.kind.clone())
                                .collect(),
                        },
                    );
                }
                IRTypeDecl::Trait(tr) => {
                    self.symbols.define(
                        &tr.name,
                        Symbol::Trait {
                            name: tr.name.clone(),
                        },
                    );
                }
            }
        }
        Ok(())
    }

    fn infer_function_return_type(
        &mut self,
        function: &IRFunction,
    ) -> Result<String, SemanticError> {
        let mut inferred_type: Option<String> = None;

        for statement in &function.body {
            match statement {
                IRStatement::Let { name, value, .. } => {
                    let ty = self.analyze_expr(value, function.is_async)?;

                    self.symbols.define(
                        name,
                        Symbol::Var {
                            name: name.clone(),
                            ty,
                        },
                    );
                }

                IRStatement::Const { name, value, .. } => {
                    let ty = self.analyze_expr(value, function.is_async)?;

                    self.symbols.define(
                        name,
                        Symbol::Const {
                            name: name.clone(),
                            ty,
                        },
                    );
                }

                IRStatement::Return(expr) => {
                    let return_type = self.analyze_expr(expr, function.is_async)?;

                    if let Some(existing_type) = &inferred_type {
                        check_type(existing_type, &return_type)?;
                    } else {
                        inferred_type = Some(return_type);
                    }
                }

                _ => {}
            }
        }
        Ok(inferred_type.unwrap_or_else(|| "none".to_string()))
    }

    fn analyze_functions(&mut self, funcs: &Vec<IRFunction>) -> Result<(), SemanticError> {
        for f in funcs {
            self.tooling.functions.insert(
                f.name.clone(),
                FunctionToolingInfo {
                    span: f.span.clone(),
                    params: f.params.iter().map(|p| p.ty.clone()).collect(),
                    return_type: String::new(),
                    is_async: f.is_async,
                    variables: HashMap::new(),
                    constants: HashMap::new(),
                    scoped_variables: Vec::new(),
                    scoped_constants: Vec::new(),
                    members: Vec::new(),
                },
            );
            // Parameters must be visible while inferring the return type.
            self.enter_tracked_scope();

            for p in &f.params {
                self.symbols.define(
                    &p.name,
                    Symbol::Var {
                        name: p.name.clone(),
                        ty: p.ty.clone(),
                    },
                );
            }

            let resolved_return_type = match &f.return_type {
                Some(return_type) => return_type.clone(),
                None => match self.infer_function_return_type(f) {
                    Ok(ty) => ty,
                    Err(error) => {
                        if self.mode == AnalysisMode::Strict {
                            return Err(error);
                        }

                        String::new()
                    }
                },
            };

            if let Some(function_tooling) = self.tooling.functions.get_mut(&f.name) {
                function_tooling.return_type = if f.is_async {
                    task_type(&resolved_return_type)
                } else {
                    resolved_return_type.clone()
                };
            }

            self.exit_tracked_scope();

            // Function itself remains in the outer scope.
            self.symbols.define(
                &f.name,
                Symbol::Func {
                    name: f.name.clone(),
                    params: f.params.iter().map(|p| p.ty.clone()).collect(),
                    ret: if f.is_async {
                        Some(task_type(&resolved_return_type))
                    } else {
                        Some(resolved_return_type)
                    },
                    is_async: f.is_async,
                    span: Some(f.span.clone()),
                },
            );

            // Normal function-body scope.
            self.enter_tracked_scope();

            let scope_id = self.current_scope_id();

            let parent_id = self.scope_parents[&scope_id];

            self.tooling.scopes.push(ToolingScope {
                id: scope_id,
                parent_id,
                start_line: f.span.line,
                end_line: f.span.end_line,
            });

            for p in &f.params {
                self.symbols.define(
                    &p.name,
                    Symbol::Var {
                        name: p.name.clone(),
                        ty: p.ty.clone(),
                    },
                );
            }

            for stmt in &f.body {
                let result = self.analyze_statement(stmt, f.is_async, &f.name);

                if self.mode == AnalysisMode::Strict {
                    result?;
                }
            }

            self.exit_tracked_scope();
        }

        Ok(())
    }
    fn analyze_statement(
        &mut self,
        stmt: &IRStatement,
        is_async: bool,
        function_name: &str,
    ) -> Result<(), SemanticError> {
        match stmt {
            IRStatement::Let { name, value, span } => {
                let ty = self.analyze_expr(value, is_async)?;

                self.symbols.define(
                    name,
                    Symbol::Var {
                        name: name.clone(),
                        ty: ty.clone(),
                    },
                );

                let scope_id = self.current_scope_id();

                if let Some(function) = self.tooling.functions.get_mut(function_name) {
                    function.variables.insert(
                        name.clone(),
                        ToolingSymbol {
                            ty: ty.clone(),
                            span: span.clone(),
                        },
                    );

                    function.scoped_variables.push(ScopedToolingSymbol {
                        name: name.clone(),
                        ty,
                        span: span.clone(),
                        scope_id,
                    });
                }
            }
            IRStatement::Const { name, value, span } => {
                let ty = self.analyze_expr(value, is_async)?;

                self.symbols.define(
                    name,
                    Symbol::Const {
                        name: name.clone(),
                        ty: ty.clone(),
                    },
                );

                let scope_id = self.current_scope_id();

                if let Some(function) = self.tooling.functions.get_mut(function_name) {
                    function.constants.insert(
                        name.clone(),
                        ToolingSymbol {
                            ty: ty.clone(),
                            span: span.clone(),
                        },
                    );

                    function.scoped_constants.push(ScopedToolingSymbol {
                        name: name.clone(),
                        ty,
                        span: span.clone(),
                        scope_id,
                    });
                }
            }
            IRStatement::Return(expr) => {
                self.analyze_expr(expr, is_async)?;
            }
            IRStatement::Loop(body) => {
                for s in body {
                    self.analyze_statement(s, is_async, function_name)?;
                }
            }
            IRStatement::If(if_node) => {
                self.analyze_expr(&if_node.condition, is_async)?;

                self.enter_tracked_scope();

                let scope_id = self.current_scope_id();

                let parent_id = self.scope_parents[&scope_id];

                self.tooling.scopes.push(ToolingScope {
                    id: scope_id,
                    parent_id,
                    start_line: if_node.then_span.line,
                    end_line: if_node.then_span.end_line,
                });

                let then_result = (|| -> Result<(), SemanticError> {
                    for s in &if_node.then_branch {
                        self.analyze_statement(s, is_async, function_name)?;
                    }
                    Ok(())
                })();

                self.exit_tracked_scope();
                then_result?;

                self.enter_tracked_scope();

                if let Some(span) = &if_node.else_span {
                    let scope_id = self.current_scope_id();
                    let parent_id = self.scope_parents[&scope_id];

                    self.tooling.scopes.push(ToolingScope {
                        id: scope_id,
                        parent_id,
                        start_line: span.line,
                        end_line: span.end_line,
                    });
                }

                let else_result = (|| -> Result<(), SemanticError> {
                    for s in &if_node.else_branch {
                        self.analyze_statement(s, is_async, function_name)?;
                    }
                    Ok(())
                })();

                self.exit_tracked_scope();
                else_result?;
            }
            IRStatement::Match(m) => {
                let scrutinee_type = self.analyze_expr(&m.scrutinee, is_async)?;

                validate_match_arms(&m.arms, &scrutinee_type, &self.symbols)?;

                for arm in &m.arms {
                    for statement in &arm.body {
                        self.analyze_statement(statement, is_async, function_name)?;
                    }
                }

                if let Some(otherwise) = &m.otherwise {
                    for statement in otherwise {
                        self.analyze_statement(statement, is_async, function_name)?;
                    }
                }
            }
            IRStatement::Try(t) => {
                for s in &t.try_body {
                    self.analyze_statement(s, is_async, function_name)?;
                }

                for s in &t.catch_body {
                    self.analyze_statement(s, is_async, function_name)?;
                }

                for s in &t.finally_body {
                    self.analyze_statement(s, is_async, function_name)?;
                }
            }
            IRStatement::Move(move_node) => {
                let source_name = match &move_node.source {
                    IRExpr::Var(var) => Some(var.name.clone()),
                    _ => None,
                };

                let source_type = self.analyze_expr(&move_node.source, is_async)?;

                let target_name = match &move_node.target {
                    IRExpr::Var(var) => var.name.clone(),
                    _ => {
                        return Err(SemanticError::UndefinedSymbol {
                            name: "MOVE target must be an identifier".to_string(),
                            line: 1,
                            column: 1,
                            end_line: 1,
                            end_column: 2,
                        });
                    }
                };

                check_ownership(OwnershipOp::Move, &source_type)?;

                self.symbols.define(
                    &target_name,
                    Symbol::Var {
                        name: target_name.clone(),
                        ty: source_type,
                    },
                );
                if let Some(source_name) = source_name {
                    self.moved_symbols.insert(source_name);
                }
            }
            IRStatement::Clone(clone_node) => {
                let source_type = self.analyze_expr(&clone_node.source, is_async)?;

                let target_name = match &clone_node.target {
                    IRExpr::Var(var) => var.name.clone(),
                    _ => {
                        return Err(SemanticError::UndefinedSymbol {
                            name: "CLONE target must be an identifier".to_string(),
                            line: 1,
                            column: 1,
                            end_line: 1,
                            end_column: 2,
                        });
                    }
                };

                check_ownership(OwnershipOp::Clone, &source_type)?;

                self.symbols.define(
                    &target_name,
                    Symbol::Var {
                        name: target_name.clone(),
                        ty: source_type,
                    },
                );
            }
            IRStatement::Expr(expr) => {
                self.analyze_expr(expr, is_async)?;
            }
        }
        Ok(())
    }

    fn analyze_expr(&mut self, expr: &IRExpr, is_async: bool) -> Result<String, SemanticError> {
        match expr {
            IRExpr::Literal(literal) => {
                if let IRLiteral::List(items) = literal {
                    if let Some(first) = items.first() {
                        let first_type = self.analyze_expr(first, is_async)?;

                        for item in &items[1..] {
                            let item_type = self.analyze_expr(item, is_async)?;

                            let compatible = first_type == item_type
                                || (matches!(first_type.as_str(), "bool" | "none")
                                    && matches!(item_type.as_str(), "bool" | "none"));

                            if !compatible {
                                return Err(SemanticError::TypeMismatch {
                                    expected: first_type.clone(),
                                    actual: item_type,
                                    span: None,
                                });
                            }
                        }
                    }
                }

                Ok(self.literal_type(literal))
            }
            IRExpr::MemberAccess(access) => {
                let object_type = self.analyze_expr(&access.object, is_async)?;

                match self.symbols.resolve(&object_type) {
                    Some(Symbol::Type { fields, .. }) => fields
                        .iter()
                        .find(|(name, _)| name.eq_ignore_ascii_case(&access.member))
                        .map(|(_, field_type)| field_type.clone())
                        .ok_or_else(|| SemanticError::UndefinedSymbol {
                            name: format!("{}.{}", object_type, access.member),
                            line: access.span.line,
                            column: access.span.column,
                            end_line: access.span.end_line,
                            end_column: access.span.end_column,
                        }),

                    _ => Err(SemanticError::UndefinedSymbol {
                        name: format!("{}.{}", object_type, access.member),
                        line: access.span.line,
                        column: access.span.column,
                        end_line: access.span.end_line,
                        end_column: access.span.end_column,
                    }),
                }
            }

            IRExpr::ObjectInit(init) => {
                for value in init.fields.values() {
                    self.analyze_expr(value, is_async)?;
                }

                Ok(init.type_name.clone())
            }

            IRExpr::Var(var) => {
                if self.moved_symbols.contains(&var.name) {
                    return Err(SemanticError::UseAfterMove {
                        name: var.name.clone(),
                        line: var.span.line,
                        column: var.span.column,
                        end_line: var.span.end_line,
                        end_column: var.span.end_column,
                    });
                }
                if let Some(symbol) = self.symbols.resolve(&var.name) {
                    match symbol {
                        Symbol::Var { ty, .. } => Ok(ty.clone()),

                        Symbol::Const { ty, .. } => Ok(ty.clone()),

                        _ => Err(SemanticError::UndefinedSymbol {
                            name: var.name.clone(),
                            line: var.span.line,
                            column: var.span.column,
                            end_line: var.span.end_line,
                            end_column: var.span.end_column,
                        }),
                    }
                } else {
                    Err(SemanticError::UndefinedSymbol {
                        name: var.name.clone(),
                        line: var.span.line,
                        column: var.span.column,
                        end_line: var.span.end_line,
                        end_column: var.span.end_column,
                    })
                }
            }

            IRExpr::Binary(binary) => {
                let left = self.analyze_expr(&binary.left, is_async)?;

                match binary.kind.as_str() {
                    "AS" => {
                        let target_type = match binary.right.as_ref() {
                            IRExpr::Var(var) => var.name.clone(),

                            _ => {
                                return Err(SemanticError::UndefinedSymbol {
                                    name: ("Expected type name after AS").to_string(),
                                    line: 1,
                                    column: 1,
                                    end_line: 1,
                                    end_column: 2,
                                });
                            }
                        };

                        check_as_cast(&left, &target_type)?;

                        Ok(target_type)
                    }

                    "IS" => {
                        let target_type = match binary.right.as_ref() {
                            IRExpr::Var(var) => var.name.clone(),

                            _ => {
                                return Err(SemanticError::UndefinedSymbol {
                                    name: ("Expected type name after IS").to_string(),
                                    line: 1,
                                    column: 1,
                                    end_line: 1,
                                    end_column: 2,
                                });
                            }
                        };

                        let _ = check_is(&left, &target_type);

                        Ok("bool".to_string())
                    }

                    "EQ" | "NEQ" | "GT" | "GTE" | "LT" | "LTE" => {
                        let right = self.analyze_expr(&binary.right, is_async)?;

                        let mixed_numeric = matches!(left.as_str(), "int" | "float")
                            && matches!(right.as_str(), "int" | "float");

                        if !mixed_numeric {
                            check_type(&left, &right).map_err(|error| match error {
                                SemanticError::TypeMismatch {
                                    expected, actual, ..
                                } => SemanticError::TypeMismatch {
                                    expected,
                                    actual,
                                    span: Some(binary.span.clone()),
                                },
                                other => other,
                            })?;
                        }

                        let supported = match binary.kind.as_str() {
                            "EQ" | "NEQ" => {
                                matches!(left.as_str(), "int" | "float" | "string" | "bool")
                            }

                            "GT" | "GTE" | "LT" | "LTE" => {
                                matches!(left.as_str(), "int" | "float" | "bool")
                            }

                            _ => unreachable!(),
                        };

                        if !supported {
                            return Err(SemanticError::UnsupportedBinaryOperator {
                                operator: binary.kind.clone(),
                                operand_type: left,
                                line: binary.span.line,
                                column: binary.span.column,
                                end_line: binary.span.end_line,
                                end_column: binary.span.end_column,
                            });
                        }

                        Ok("bool".to_string())
                    }

                    "ADD" | "SUB" | "MUL" | "DIV" | "MOD" => {
                        let right = self.analyze_expr(&binary.right, is_async)?;

                        arithmetic_result_type(binary.kind.as_str(), &left, &right).map_err(
                            |error| match error {
                                SemanticError::TypeMismatch {
                                    expected, actual, ..
                                } => SemanticError::TypeMismatch {
                                    expected,
                                    actual,
                                    span: Some(binary.span.clone()),
                                },
                                other => other,
                            },
                        )
                    }

                    _ => {
                        let right = self.analyze_expr(&binary.right, is_async)?;
                        check_type(&left, &right).map_err(|error| match error {
                            SemanticError::TypeMismatch {
                                expected, actual, ..
                            } => SemanticError::TypeMismatch {
                                expected,
                                actual,
                                span: Some(binary.span.clone()),
                            },
                            other => other,
                        })?;
                        Ok(left)
                    }
                }
            }

            IRExpr::Unary(unary) => {
                let inner = self.analyze_expr(&unary.expr, is_async)?;

                match unary.kind.as_str() {
                    "MOVE" => {
                        check_ownership(OwnershipOp::Move, &inner)?;

                        Ok(inner)
                    }

                    "CLONE" => {
                        check_ownership(OwnershipOp::Clone, &inner)?;

                        Ok(inner)
                    }

                    "BORROW" => {
                        check_ownership(OwnershipOp::Borrow, &inner)?;

                        Ok(inner)
                    }

                    "NEG" => {
                        if matches!(inner.as_str(), "int" | "float") {
                            Ok(inner)
                        } else {
                            Err(SemanticError::UnsupportedUnaryOperator {
                                operator: unary.kind.clone(),
                                operand_type: inner,
                                span: Some(unary.span.clone()),
                            })
                        }
                    }

                    _ => Ok(inner),
                }
            }

            IRExpr::Call { func, args } => {
                if func.eq_ignore_ascii_case("AWAIT") {
                    // S3005-01:
                    // AWAIT may only be used inside an ASYNC FUNC.
                    if !is_async {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::AwaitOutsideAsync,
                        });
                    }

                    // AWAIT currently accepts exactly one operand.
                    if args.len() != 1 {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::AwaitNonAwaitable,
                        });
                    }

                    let awaited_type = self.analyze_expr(&args[0], is_async)?;

                    return unwrap_awaitable_type(&awaited_type).ok_or(
                        SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::AwaitNonAwaitable,
                        },
                    );
                }
                if func.eq_ignore_ascii_case("SPAWN") {
                    if !is_async {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::AsyncContextViolation,
                        });
                    }

                    if args.len() != 1 {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::InvalidSpawnTarget,
                        });
                    }

                    let target = &args[0];

                    let target_type = match target {
                        IRExpr::Call {
                            func: target_func, ..
                        } => {
                            let symbol = self.symbols.resolve(target_func).ok_or_else(|| {
                                SemanticError::InvalidAsyncUsage {
                                    violation: AsyncViolation::InvalidSpawnTarget,
                                }
                            })?;

                            match symbol {
                                Symbol::Func {
                                    ret,
                                    is_async: true,
                                    ..
                                } => {
                                    let return_type =
                                        ret.clone().unwrap_or_else(|| task_type("none"));

                                    unwrap_task_type(&return_type)
                                        .unwrap_or_else(|| "none".to_string())
                                }

                                _ => {
                                    return Err(SemanticError::InvalidAsyncUsage {
                                        violation: AsyncViolation::InvalidSpawnTarget,
                                    });
                                }
                            }
                        }

                        _ => {
                            return Err(SemanticError::InvalidAsyncUsage {
                                violation: AsyncViolation::InvalidSpawnTarget,
                            });
                        }
                    };

                    return Ok(process_handle_type(&target_type));
                }

                if func.eq_ignore_ascii_case("SEND") {
                    if !is_async {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::AsyncContextViolation,
                        });
                    }

                    if args.len() != 2 {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::InvalidSendTarget,
                        });
                    }

                    let value_type = self.analyze_expr(&args[0], is_async)?;

                    let handle_type = self.analyze_expr(&args[1], is_async)?;

                    let expected_type = unwrap_process_handle_type(&handle_type).ok_or(
                        SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::InvalidSendTarget,
                        },
                    )?;

                    check_type(&expected_type, &value_type)?;

                    return Ok("none".to_string());
                }

                if func.eq_ignore_ascii_case("RECV") {
                    if !is_async {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::AsyncContextViolation,
                        });
                    }

                    // RECV currently accepts exactly one source.
                    if args.len() != 1 {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::InvalidRecvSource,
                        });
                    }

                    // The source must be a named variable or constant.
                    let source_type = match &args[0] {
                        IRExpr::Var(var) => match self.symbols.resolve(&var.name) {
                            Some(Symbol::Var { ty, .. }) => ty.clone(),

                            Some(Symbol::Const { ty, .. }) => ty.clone(),

                            _ => {
                                return Err(SemanticError::InvalidAsyncUsage {
                                    violation: AsyncViolation::InvalidRecvSource,
                                });
                            }
                        },

                        _ => {
                            return Err(SemanticError::InvalidAsyncUsage {
                                violation: AsyncViolation::InvalidRecvSource,
                            });
                        }
                    };

                    // The source must carry ProcessHandle[T].
                    let received_type = unwrap_process_handle_type(&source_type).ok_or(
                        SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::InvalidRecvSource,
                        },
                    )?;

                    // RECV ProcessHandle[T] produces ReceiveOperation[T].
                    return Ok(receive_operation_type(&received_type));
                }
                if func.eq_ignore_ascii_case("PING") {
                    if !is_async {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::AsyncContextViolation,
                        });
                    }

                    // PING accepts exactly one direct target.
                    if args.len() != 1 {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::InvalidPingTarget,
                        });
                    }

                    // PING may directly target only SEND or RECV.
                    match &args[0] {
                        IRExpr::Call {
                            func: target_func, ..
                        } if target_func.eq_ignore_ascii_case("SEND")
                            || target_func.eq_ignore_ascii_case("RECV") => {}

                        _ => {
                            return Err(SemanticError::InvalidAsyncUsage {
                                violation: AsyncViolation::InvalidPingTarget,
                            });
                        }
                    }

                    // Analyze the nested SEND/RECV so it can enforce its own rules.
                    self.analyze_expr(&args[0], is_async)?;

                    return Ok("bool".to_string());
                }
                if func.eq_ignore_ascii_case("ESC") {
                    if !is_async {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::AsyncContextViolation,
                        });
                    }

                    if args.len() != 1 {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::InvalidEscTarget,
                        });
                    }

                    let target_type = self.analyze_expr(&args[0], is_async)?;

                    let valid = unwrap_process_handle_type(&target_type).is_some()
                        || unwrap_receive_operation_type(&target_type).is_some()
                        || unwrap_task_type(&target_type).is_some();

                    if !valid {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::InvalidEscTarget,
                        });
                    }

                    return Ok("bool".to_string());
                }

                if func.eq_ignore_ascii_case("TIMEOUT") {
                    if !is_async {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::AsyncContextViolation,
                        });
                    }

                    if args.len() != 2 {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::InvalidTimeoutTarget,
                        });
                    }

                    let target_type = self.analyze_expr(&args[0], is_async)?;

                    let duration_type = self.analyze_expr(&args[1], is_async)?;

                    let valid_target = unwrap_process_handle_type(&target_type).is_some()
                        || unwrap_receive_operation_type(&target_type).is_some()
                        || unwrap_task_type(&target_type).is_some();

                    if !valid_target {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::InvalidTimeoutTarget,
                        });
                    }

                    if duration_type != "int" {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::InvalidTimeoutTarget,
                        });
                    }

                    return Ok("bool".to_string());
                }

                if func.eq_ignore_ascii_case("SYNC") {
                    if args.len() != 1 {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::InvalidSyncTarget,
                        });
                    }

                    let target_type = self.analyze_expr(&args[0], is_async)?;

                    let synchronizable = unwrap_task_type(&target_type).is_some()
                        || unwrap_process_handle_type(&target_type).is_some()
                        || unwrap_receive_operation_type(&target_type).is_some();

                    if !synchronizable {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::InvalidSyncTarget,
                        });
                    }

                    return Ok(target_type);
                }

                if func.eq_ignore_ascii_case("CHANNEL") {
                    if args.len() != 1 {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::InvalidChannelDecl,
                        });
                    }

                    let message_type = match &args[0] {
                        IRExpr::Var(var) => var.name.clone(),

                        _ => {
                            return Err(SemanticError::InvalidAsyncUsage {
                                violation: AsyncViolation::InvalidChannelDecl,
                            });
                        }
                    };

                    return Ok(channel_type(&message_type));
                }

                if func.eq_ignore_ascii_case("TASK") {
                    if !is_async {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::AsyncContextViolation,
                        });
                    }

                    if args.len() != 1 {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::InvalidTaskTarget,
                        });
                    }

                    let valid_target = match &args[0] {
                        IRExpr::Call {
                            func: target_func, ..
                        } => {
                            target_func.eq_ignore_ascii_case("AWAIT")
                                || target_func.eq_ignore_ascii_case("SPAWN")
                                || target_func.eq_ignore_ascii_case("SEND")
                                || target_func.eq_ignore_ascii_case("RECV")
                                || target_func.eq_ignore_ascii_case("PING")
                                || target_func.eq_ignore_ascii_case("ESC")
                                || target_func.eq_ignore_ascii_case("TIMEOUT")
                        }

                        _ => false,
                    };

                    if !valid_target {
                        return Err(SemanticError::InvalidAsyncUsage {
                            violation: AsyncViolation::InvalidTaskTarget,
                        });
                    }

                    let result_type = self.analyze_expr(&args[0], is_async)?;

                    return Ok(task_type(&result_type));
                }
                // Ordinary function-call handling starts here.
                let (params, ret) = {
                    let symbol = self.symbols.resolve(func).ok_or_else(|| {
                        SemanticError::UndefinedSymbol {
                            name: func.clone(),
                            line: 1,
                            column: 1,
                            end_line: 1,
                            end_column: 2,
                        }
                    })?;

                    if let Symbol::Func { params, ret, .. } = symbol {
                        (params.clone(), ret.clone())
                    } else {
                        return Err(SemanticError::UndefinedSymbol {
                            name: func.clone(),
                            line: 1,
                            column: 1,
                            end_line: 1,
                            end_column: 2,
                        });
                    }
                };

                for (index, argument) in args.iter().enumerate() {
                    let argument_type = self.analyze_expr(argument, is_async)?;

                    if index >= params.len() {
                        return Err(SemanticError::UndefinedSymbol {
                            name: func.clone(),
                            line: 1,
                            column: 1,
                            end_line: 1,
                            end_column: 2,
                        });
                    }

                    check_type(&params[index], &argument_type)?;
                }

                Ok(ret.unwrap_or("none".to_string()))
            }
            IRExpr::Pipeline { value, func } => {
                let value_type = self.analyze_expr(value, is_async)?;

                let (params, ret) = {
                    let symbol = self.symbols.resolve(func).ok_or_else(|| {
                        SemanticError::UndefinedSymbol {
                            name: func.clone(),
                            line: 1,
                            column: 1,
                            end_line: 1,
                            end_column: 2,
                        }
                    })?;

                    if let Symbol::Func { params, ret, .. } = symbol {
                        (params.clone(), ret.clone())
                    } else {
                        return Err(SemanticError::UndefinedSymbol {
                            name: func.clone(),
                            line: 1,
                            column: 1,
                            end_line: 1,
                            end_column: 2,
                        });
                    }
                };

                if params.is_empty() {
                    return Err(SemanticError::UndefinedSymbol {
                        name: func.clone(),
                        line: 1,
                        column: 1,
                        end_line: 1,
                        end_column: 2,
                    });
                }

                check_type(&params[0], &value_type)?;

                Ok(ret.unwrap_or("none".to_string()))
            }
        }
    }

    fn literal_type(&self, literal: &IRLiteral) -> String {
        match literal {
            IRLiteral::Int(_) => "int".to_string(),

            IRLiteral::Float(_) => "float".to_string(),

            IRLiteral::String(_) => "string".to_string(),

            IRLiteral::Bool(_) => "bool".to_string(),

            IRLiteral::None => "none".to_string(),

            IRLiteral::List(_) => "list".to_string(),

            IRLiteral::Map(_) => "map".to_string(),

            IRLiteral::Lambda { .. } => "lambda".to_string(),
        }
    }
}

#[cfg(test)]
#[path = "analyzer_tests.rs"]
mod tests;
