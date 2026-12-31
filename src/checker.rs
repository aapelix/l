use std::collections::HashMap;

use crate::{
    ast::{BinOp, Expr, ExprKind, FnDecl, Item, ItemKind, Stmt, StmtKind, TypeExpr, TypeExprKind},
    span::{Diag, Res, Span},
    symbol::{Interner, Symbol},
    typed::{FuncId, LocalId, TExpr, TExprKind, TStmt, TStmtKind, Type, TypeId, Types},
};

pub struct Checker {
    interner: Interner,
    types: Types,
    locals: Vec<Local>,
    scopes: Vec<HashMap<Symbol, LocalId>>,
    type_names: HashMap<Symbol, TypeId>,
    funcs: HashMap<Symbol, (TypeId, FuncId)>,

    int: TypeId,
    bool: TypeId,
    void: TypeId,
}

impl Checker {
    pub fn new(mut interner: Interner) -> Self {
        let mut types = Types::default();
        let mut type_names = HashMap::new();

        let int = types.intern(Type::Int);
        type_names.insert(interner.intern("int"), int);
        let bool = types.intern(Type::Bool);
        type_names.insert(interner.intern("bool"), bool);
        let void = types.intern(Type::Void);
        type_names.insert(interner.intern("void"), void);

        Self {
            interner,
            types,
            locals: Vec::new(),
            scopes: Vec::new(),
            type_names,
            funcs: HashMap::new(),

            int,
            bool,
            void,
        }
    }

    fn new_local(&mut self, name: Symbol, ty: TypeId, mutable: bool) -> LocalId {
        let id = LocalId(self.locals.len() as u32);
        self.locals.push(Local { name, ty, mutable });
        self.scopes.last_mut().unwrap().insert(name, id);
        id
    }
    fn resolve(&mut self, name: Symbol, span: Span) -> Res<(TExprKind, TypeId)> {
        for scope in self.scopes.iter().rev() {
            if let Some(&id) = scope.get(&name) {
                return Ok((TExprKind::Local(id), self.locals[id.0 as usize].ty));
            }
        }
        if let Some(&(ty, id)) = self.funcs.get(&name) {
            return Ok((TExprKind::Func(id), ty));
        }
        Err(Diag {
            span,
            msg: format!("unknown name {}", self.interner.text(name)),
        })
    }

    // todo: TItem & TStmt
    pub fn typed(&mut self, items: Vec<Item>) -> Res<()> {
        for item in &items {
            match &item.kind {
                ItemKind::Fn(func) => {
                    let mut params = Vec::new();
                    for param in &func.params {
                        params.push(self.lower_type(&param.ty)?);
                    }
                    let ret = match &func.ret {
                        Some(t) => self.lower_type(t)?,
                        None => self.void,
                    };

                    let ty = self.types.intern(Type::Fn { params, ret });
                    let id = FuncId(self.funcs.len() as u32);
                    self.funcs.insert(func.name, (ty, id));
                }
            }
        }

        for item in items {
            match item.kind {
                ItemKind::Fn(func) => {
                    self.check_fn(&func)?;
                }
            }
        }

        Ok(())
    }

    pub fn check_fn(&mut self, func: &FnDecl) -> Res<()> {
        self.locals.clear();
        self.scopes.clear();
        self.scopes.push(HashMap::new());

        for param in &func.params {
            let ty = self.lower_type(&param.ty)?;
            self.new_local(param.name, ty, false);
        }

        let ret = match &func.ret {
            Some(t) => self.lower_type(t)?,
            None => self.void,
        };
        let body = self.check(&func.body, ret)?;
        println!("{body:#?}");

        Ok(())
    }
    pub fn check_stmt(&mut self, stmt: &Stmt) -> Res<TStmt> {
        match &stmt.kind {
            StmtKind::Let {
                name,
                mutable,
                ty,
                value,
            } => {
                let value = match ty {
                    Some(ty) => self.check(value, self.lower_type(ty)?)?,
                    None => self.infer(value)?,
                };

                let id = self.new_local(*name, value.ty, *mutable);

                Ok(TStmt {
                    kind: TStmtKind::Let { id, value },
                    span: stmt.span,
                })
            }
            StmtKind::Expr(e) => {
                let e = self.infer(e)?;
                Ok(TStmt {
                    kind: TStmtKind::Expr(e),
                    span: stmt.span,
                })
            }
            StmtKind::Assign { target, op, value } => {
                let target = self.infer(target)?;
                if let TExprKind::Local(id) = target.kind {
                    let local = &self.locals[id.0 as usize];
                    if !local.mutable {
                        return Err(Diag {
                            span: stmt.span,
                            msg: format!("cannot assign to non mutable"),
                        });
                    }
                    let value = self.check(value, target.ty)?;
                    Ok(TStmt {
                        kind: TStmtKind::Assign {
                            target: id,
                            op: *op,
                            value,
                        },
                        span: stmt.span,
                    })
                } else {
                    Err(Diag {
                        span: stmt.span,
                        msg: format!("cannot assign to {:?}", target.kind),
                    })
                }
            }
        }
    }

    // what type does this have
    pub fn infer(&mut self, e: &Expr) -> Res<TExpr> {
        let (kind, ty) = match &e.kind {
            ExprKind::Int(n) => (TExprKind::Int(*n), self.int),
            ExprKind::Binary { op, lhs, rhs } => {
                let lhs = Box::new(self.check(lhs, self.int)?);
                let rhs = Box::new(self.check(rhs, self.int)?);
                let ty = match op {
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div => self.int, // todo: floats
                    BinOp::Lt | BinOp::Gt | BinOp::Le | BinOp::Ge => self.bool,
                };
                (TExprKind::Binary { op: *op, lhs, rhs }, ty)
            }
            ExprKind::Name(name) => self.resolve(*name, e.span)?,
            ExprKind::Call { callee, args } => {
                let callee = self.infer(callee)?;
                let ty = self.types.get(callee.ty).clone();
                match ty {
                    Type::Fn { params, ret } => {
                        if params.len() != args.len() {
                            return Err(Diag {
                                span: e.span,
                                msg: format!(
                                    "expected {} arguments, got {}",
                                    params.len(),
                                    args.len(),
                                ),
                            });
                        }

                        let mut targs = Vec::new();
                        for (arg, param) in args.iter().zip(params) {
                            let arg = self.check(arg, param)?;
                            targs.push(arg);
                        }

                        (
                            TExprKind::Call {
                                callee: Box::new(callee),
                                args: targs,
                            },
                            ret,
                        )
                    }
                    _ => {
                        return Err(Diag {
                            span: e.span,
                            msg: format!("cannot call non function"),
                        });
                    }
                }
            }
            ExprKind::If { cond, then, els } => {
                let cond = self.check(cond, self.bool)?;
                match els {
                    Some(els) => {
                        let then = self.infer(then)?;
                        let then_ty = then.ty;
                        let els = self.check(els, then_ty)?;
                        (
                            TExprKind::If {
                                cond: Box::new(cond),
                                then: Box::new(then),
                                els: Some(Box::new(els)),
                            },
                            then_ty,
                        )
                    }
                    None => (
                        TExprKind::If {
                            cond: Box::new(cond),
                            then: Box::new(self.check(then, self.void)?),
                            els: None,
                        },
                        self.void,
                    ),
                }
            }
            ExprKind::Block(block) => {
                self.scopes.push(HashMap::new());
                let mut stmts = Vec::new();
                for stmt in &block.stmts {
                    stmts.push(self.check_stmt(&stmt)?);
                }

                let (tail, ty) = if let Some(tail) = &block.tail {
                    let tail = self.infer(tail)?;
                    let ty = tail.ty;
                    (Some(Box::new(tail)), ty)
                } else {
                    (None, self.void)
                };

                self.scopes.pop();

                (TExprKind::Block { stmts, tail }, ty)
            }
        };
        Ok(TExpr {
            kind,
            ty,
            span: e.span,
        })
    }
    // must have this type
    pub fn check(&mut self, e: &Expr, want: TypeId) -> Res<TExpr> {
        let got = self.infer(e)?;
        if got.ty != want {
            return Err(Diag {
                span: e.span,
                msg: format!(
                    "expected {:?}, got {:?}",
                    self.types.get(want),
                    self.types.get(got.ty)
                ),
            });
        }
        Ok(got)
    }

    fn lower_type(&self, t: &TypeExpr) -> Res<TypeId> {
        match &t.kind {
            TypeExprKind::Name(name) => match self.type_names.get(name) {
                Some(&id) => Ok(id),
                None => Err(Diag {
                    span: t.span,
                    msg: format!("unknown type {}", self.interner.text(*name)),
                }),
            },
        }
    }
}

pub struct Local {
    name: Symbol,
    ty: TypeId,
    mutable: bool,
}
