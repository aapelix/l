use std::collections::HashMap;

use crate::{ast::BinOp, span::Span};

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Type {
    Int,
    Bool,
    Void,
    Fn { params: Vec<TypeId>, ret: TypeId },
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TypeId(pub u32);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LocalId(pub u32);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FuncId(pub u32);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DefId(pub u32);

#[derive(Debug)]
pub struct TStmt {
    pub kind: TStmtKind,
    pub span: Span,
}
#[derive(Debug)]
pub enum TStmtKind {
    Let {
        id: LocalId,
        value: TExpr,
    },
    Assign {
        target: LocalId,
        op: Option<BinOp>,
        value: TExpr,
    },
    Expr(TExpr),
}

#[derive(Debug)]
pub struct TExpr {
    pub kind: TExprKind,
    pub ty: TypeId,
    pub span: Span,
}
#[derive(Debug)]
pub enum TExprKind {
    Int(i64),
    Local(LocalId),
    Func(FuncId),
    Call {
        callee: Box<TExpr>,
        args: Vec<TExpr>,
    },
    If {
        cond: Box<TExpr>,
        then: Box<TExpr>,
        els: Option<Box<TExpr>>,
    },
    Binary {
        op: BinOp,
        lhs: Box<TExpr>,
        rhs: Box<TExpr>,
    },
    Block {
        stmts: Vec<TStmt>,
        tail: Option<Box<TExpr>>,
    },
}

#[derive(Default)]
pub struct Types {
    map: HashMap<Type, TypeId>,
    list: Vec<Type>,
}
impl Types {
    pub fn intern(&mut self, t: Type) -> TypeId {
        if let Some(&id) = self.map.get(&t) {
            return id;
        }
        let id = TypeId(self.list.len() as u32);
        self.list.push(t.clone());
        self.map.insert(t, id);
        id
    }
    pub fn get(&self, id: TypeId) -> &Type {
        &self.list[id.0 as usize]
    }
}
