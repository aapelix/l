use crate::{span::Span, symbol::Symbol};

#[derive(Debug)]
pub struct Item {
    pub kind: ItemKind,
    pub span: Span,
}
#[derive(Debug)]
pub enum ItemKind {
    Fn(FnDecl),
}

#[derive(Debug)]
pub struct FnDecl {
    pub name: Symbol,
    pub params: Vec<Param>,
    pub ret: Option<TypeExpr>, // None = void
    pub body: Expr,
}
#[derive(Debug)]
pub struct Param {
    pub name: Symbol,
    pub ty: TypeExpr,
    pub span: Span,
}

#[derive(Debug)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}
#[derive(Debug)]
pub enum StmtKind {
    // x := 1, mut x: int = 1, x: int = 1
    Let {
        name: Symbol,
        mutable: bool,
        ty: Option<TypeExpr>, // none for :=
        value: Expr,
    },
    Assign {
        target: Expr,
        op: Option<BinOp>, // +=
        value: Expr,
    },
    // For
    // Return
    // Break
    // Continue
    Expr(Expr),
}

#[derive(Debug)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}
#[derive(Debug)]
pub enum ExprKind {
    Int(i64),
    Name(Symbol),
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },
    If {
        cond: Box<Expr>,
        then: Box<Expr>,
        els: Option<Box<Expr>>,
    },
    Block(Block),
    Binary {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
}

#[derive(Debug)]
pub struct Block {
    pub stmts: Vec<Stmt>,
    pub tail: Option<Box<Expr>>, // value
}

#[derive(Debug)]
pub struct TypeExpr {
    pub kind: TypeExprKind,
    pub span: Span,
}
#[derive(Debug)]
pub enum TypeExprKind {
    Name(Symbol),
    // List, Map, Option, Result, Func,
}

#[derive(Debug, Clone, Copy)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Lt,
    Gt,
    Le,
    Ge,
}
