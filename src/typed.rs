use crate::span::Span;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TypeId(u32);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LocalId(u32);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FuncId(u32);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DefId(u32);

pub struct TExpr {
    pub kind: TExprKind,
    pub ty: TypeId,
    pub span: Span,
}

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
}
