use crate::{
    ast::{
        BinOp, Block, Expr, ExprKind, FnDecl, Item, ItemKind, Param, Stmt, StmtKind, TypeExpr,
        TypeExprKind,
    },
    lexer::{
        Lexer, Token,
        TokenKind::{self, RBrace},
    },
    span::{Diag, Res, Span},
    symbol::{Interner, Symbol},
};

pub struct Parser {
    lexer: Lexer,
    curr: Token,
    prev: Span,
}

impl Parser {
    pub fn new(src: String) -> Self {
        let mut lexer = Lexer::new(src);
        let curr = lexer.next();
        Self {
            lexer,
            curr,
            prev: Span::default(),
        }
    }
    pub fn into_interner(self) -> Interner {
        self.lexer.interner
    }

    pub fn parse(&mut self) -> Res<Vec<Item>> {
        let mut items = Vec::new();
        while self.curr.kind != TokenKind::Eof {
            items.push(self.parse_item()?);
        }
        Ok(items)
    }

    pub fn parse_item(&mut self) -> Res<Item> {
        match self.curr.kind {
            // fn name(i: t, i2: t2): t3 = {}
            TokenKind::Fn => self.parse_fn(),
            _ => Err(Diag {
                span: self.curr.span,
                msg: format!("expected fn, got {:?}", self.curr.kind),
            }),
        }
    }
    pub fn parse_fn(&mut self) -> Res<Item> {
        let start = self.curr.span;
        self.expect(TokenKind::Fn)?;
        let ident = self.parse_ident()?;
        self.expect(TokenKind::LParen)?;

        let mut params = Vec::new();
        while self.curr.kind != TokenKind::RParen {
            let p_start = self.curr.span;
            let p_ident = self.parse_ident()?;
            self.expect(TokenKind::Colon)?;
            let p_ty = self.parse_type()?;
            params.push(Param {
                name: p_ident,
                ty: p_ty,
                span: p_start.to(self.prev),
            });

            if !self.eat(TokenKind::Comma) {
                break;
            }
        }
        self.expect(TokenKind::RParen)?;

        let ret = if self.eat(TokenKind::Colon) {
            Some(self.parse_type()?)
        } else {
            None
        };

        self.expect(TokenKind::Equals)?;
        let body = self.parse_expr(0)?;

        Ok(Item {
            kind: ItemKind::Fn(FnDecl {
                name: ident,
                params,
                ret,
                body,
            }),
            span: start.to(self.prev),
        })
    }

    pub fn parse_expr(&mut self, min_power: u8) -> Res<Expr> {
        let mut lhs = self.parse_atom()?;
        while !self.curr.newline_before {
            if self.eat(TokenKind::LParen) {
                let mut args = Vec::new();
                while self.curr.kind != TokenKind::RParen {
                    args.push(self.parse_expr(0)?);
                    if !self.eat(TokenKind::Comma) {
                        break;
                    }
                }
                self.expect(TokenKind::RParen)?;
                let span = lhs.span.to(self.prev);
                lhs = Expr {
                    kind: ExprKind::Call {
                        callee: Box::new(lhs),
                        args,
                    },
                    span,
                };
                continue;
            }
            let Some((op, power)) = binary_op(self.curr.kind) else {
                break;
            };
            if power <= min_power {
                break;
            }
            self.advance();
            let rhs = self.parse_expr(power)?;
            let span = lhs.span.to(rhs.span);
            lhs = Expr {
                kind: ExprKind::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                span,
            };
        }
        Ok(lhs)
    }
    pub fn parse_atom(&mut self) -> Res<Expr> {
        let span = self.curr.span;
        match self.curr.kind {
            TokenKind::Int(i) => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::Int(i),
                    span,
                })
            }
            TokenKind::Ident(ident) => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::Name(ident),
                    span,
                })
            }
            TokenKind::LParen => {
                self.advance();
                let expr = self.parse_expr(0)?;
                self.expect(TokenKind::RParen)?;
                Ok(expr)
            }
            TokenKind::If => {
                self.advance();
                let cond = self.parse_expr(0)?;
                if self.curr.kind != TokenKind::LBrace {
                    return Err(Diag {
                        span: span.to(self.prev),
                        msg: format!("expected block after if condition"),
                    });
                }
                let then = self.parse_expr(0)?;
                let els = if self.eat(TokenKind::Else) {
                    if !matches!(self.curr.kind, TokenKind::LBrace | TokenKind::If) {
                        return Err(Diag {
                            span: span.to(self.prev),
                            msg: format!("expected block or if after else"),
                        });
                    }
                    Some(Box::new(self.parse_expr(0)?))
                } else {
                    None
                };

                Ok(Expr {
                    kind: ExprKind::If {
                        cond: Box::new(cond),
                        then: Box::new(then),
                        els,
                    },
                    span: span.to(self.prev),
                })
            }
            TokenKind::LBrace => {
                self.advance();
                let mut stmts = Vec::new();
                while self.curr.kind != TokenKind::RBrace {
                    stmts.push(self.parse_stmt()?);
                }
                self.expect(RBrace)?;
                let tail = stmts
                    .pop_if(|s| matches!(s.kind, StmtKind::Expr(_)))
                    .map(|s| {
                        let StmtKind::Expr(e) = s.kind else {
                            unreachable!()
                        };
                        Box::new(e)
                    });
                Ok(Expr {
                    kind: ExprKind::Block(Block { stmts, tail }),
                    span: span.to(self.prev),
                })
            }
            _ => Err(Diag {
                span,
                msg: format!("expected value, got {:?}", self.curr.kind),
            }),
        }
    }
    pub fn parse_stmt(&mut self) -> Res<Stmt> {
        let start = self.curr.span;
        let mutable = self.eat(TokenKind::Mut);
        let first = self.parse_expr(0)?;
        let kind = match (self.curr.kind, &first.kind) {
            // name := value
            (TokenKind::ColonEquals, &ExprKind::Name(name)) => {
                self.advance();
                StmtKind::Let {
                    name,
                    mutable,
                    ty: None,
                    value: self.parse_expr(0)?,
                }
            }
            // name: ty = value
            (TokenKind::Colon, &ExprKind::Name(name)) => {
                self.advance();
                let ty = self.parse_type()?;
                self.expect(TokenKind::Equals)?;
                StmtKind::Let {
                    name,
                    mutable,
                    ty: Some(ty),
                    value: self.parse_expr(0)?,
                }
            }
            // name = value (assign)
            (TokenKind::Equals, _) => {
                if mutable {
                    return Err(Diag {
                        span: start.to(self.prev),
                        msg: "unexpected mut on assign".to_string(),
                    });
                }
                self.advance();
                StmtKind::Assign {
                    target: first,
                    op: None,
                    value: self.parse_expr(0)?,
                }
            }
            // +=, -=, *= etc
            _ => StmtKind::Expr(first),
        };

        Ok(Stmt {
            kind,
            span: start.to(self.prev),
        })
    }

    pub fn parse_ident(&mut self) -> Res<Symbol> {
        if let TokenKind::Ident(sym) = self.curr.kind {
            self.advance();
            Ok(sym)
        } else {
            Err(Diag {
                span: self.curr.span,
                msg: format!("expected identifer, got {:?}", self.curr.kind),
            })
        }
    }

    pub fn parse_type(&mut self) -> Res<TypeExpr> {
        // let start = self.current_span();
        let mut ty = self.parse_type_base()?;
        loop {
            //let kind = if self.eat(Token::Question) {
            //    TypeExprKind::Option(Box::new(ty))
            //} else if self.eat(Token::Bang) {
            //    let err = self.parse_type_base();
            //    TypeExprKind::Result(Box::new(ty), Box::new(err))
            //} else {
            return Ok(ty);
            //};
            // ty = TypeExpr { kind, span: start.to(self.prev_span()) };
        }
    }
    pub fn parse_type_base(&mut self) -> Res<TypeExpr> {
        let span = self.curr.span;
        let kind = match self.curr.kind {
            TokenKind::Ident(sym) => TypeExprKind::Name(sym),
            _ => {
                return Err(Diag {
                    span: self.curr.span,
                    msg: format!("expected type, got {:?}", self.curr.kind),
                });
            }
        };
        self.advance();
        Ok(TypeExpr { kind, span })
    }

    fn advance(&mut self) {
        self.prev = self.curr.span;
        self.curr = self.lexer.next();
    }
    fn expect(&mut self, kind: TokenKind) -> Res<()> {
        if self.curr.kind != kind {
            return Err(Diag {
                span: self.curr.span,
                msg: format!("expected {:?}, got {:?}", kind, self.curr.kind),
            });
        }
        self.advance();
        Ok(())
    }
    fn eat(&mut self, kind: TokenKind) -> bool {
        if self.curr.kind == kind {
            self.advance();
            true
        } else {
            false
        }
    }
}

pub fn binary_op(kind: TokenKind) -> Option<(BinOp, u8)> {
    match kind {
        TokenKind::Less => Some((BinOp::Lt, 1)),
        TokenKind::Greater => Some((BinOp::Gt, 1)),
        TokenKind::LessEqual => Some((BinOp::Le, 1)),
        TokenKind::GreaterEqual => Some((BinOp::Ge, 1)),
        TokenKind::Plus => Some((BinOp::Add, 2)),
        TokenKind::Minus => Some((BinOp::Sub, 2)),
        TokenKind::Star => Some((BinOp::Mul, 3)),
        TokenKind::Slash => Some((BinOp::Div, 3)),
        _ => None,
    }
}
