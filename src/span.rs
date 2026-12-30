#[derive(Debug, Clone, Copy, Default)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}
impl Span {
    pub fn to(&self, s: Span) -> Span {
        Span {
            start: self.start,
            end: s.end,
        }
    }
}

pub struct Diag {
    pub span: Span,
    pub msg: String,
}
pub type Res<T> = Result<T, Diag>;
