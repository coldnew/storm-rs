//! JSX parser for Storm proc macro.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::collections::VecDeque;
use syn::{Error, Result};

#[derive(Debug, Clone)]
pub struct JsxElement {
    pub tag: String,
    pub props: Vec<JsxProp>,
    pub children: Vec<JsxNode>,
    pub self_closing: bool,
}

#[derive(Debug, Clone)]
pub struct JsxProp {
    pub key: String,
    pub value: PropValue,
}

#[derive(Debug, Clone)]
pub enum PropValue {
    Bool,
    Str(String),
    Expr(proc_macro2::TokenStream),
}

#[derive(Debug, Clone)]
pub struct JsxText {
    pub value: String,
}

#[derive(Debug, Clone)]
pub struct JsxExpr {
    pub value: proc_macro2::TokenStream,
}

#[derive(Debug, Clone)]
pub enum JsxNode {
    Element(JsxElement),
    Text(JsxText),
    Expr(JsxExpr),
}

struct TokenBuf {
    buf: VecDeque<TokenTree>,
}

impl TokenBuf {
    fn from_stream(stream: TokenStream) -> Self {
        Self {
            buf: stream.into_iter().collect(),
        }
    }

    fn next(&mut self) -> Option<TokenTree> {
        self.buf.pop_front()
    }

    fn peek(&mut self) -> Option<&TokenTree> {
        self.buf.front()
    }

    fn peek_is_punct(&mut self, c: char) -> bool {
        matches!(self.peek(), Some(TokenTree::Punct(p)) if p.as_char() == c)
    }

    fn peek_is_literal(&mut self) -> bool {
        matches!(self.peek(), Some(TokenTree::Literal(_)))
    }

    fn peek_is_ident(&mut self) -> bool {
        matches!(self.peek(), Some(TokenTree::Ident(_)))
    }

    fn peek_n(&mut self, n: usize) -> Vec<TokenTree> {
        self.buf.iter().take(n).cloned().collect()
    }

    fn is_close_tag_ahead(&mut self, tag: &str) -> bool {
        let ahead = self.peek_n(4);
        ahead.len() >= 3
            && matches!(&ahead[0], TokenTree::Punct(p) if p.as_char() == '<')
            && matches!(&ahead[1], TokenTree::Punct(p) if p.as_char() == '/')
            && matches!(&ahead[2], TokenTree::Ident(i) if i.to_string().to_lowercase() == tag.to_lowercase())
            && matches!(ahead.get(3), Some(TokenTree::Punct(p)) if p.as_char() == '>')
    }
}

pub fn parse_jsx(input: TokenStream) -> Result<Vec<JsxNode>> {
    let mut buf = TokenBuf::from_stream(input);
    parse_nodes(&mut buf)
}

fn parse_nodes(buf: &mut TokenBuf) -> Result<Vec<JsxNode>> {
    let mut nodes = Vec::new();
    loop {
        match buf.peek() {
            None => break,
            Some(TokenTree::Punct(p)) if p.as_char() == '<' => {
                nodes.push(parse_element(buf)?);
            }
            Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace => {
                let expr: proc_macro2::TokenStream = g.stream();
                nodes.push(JsxNode::Expr(JsxExpr { value: expr }));
                buf.next();
            }
            Some(TokenTree::Literal(_)) => {
                if let Some(TokenTree::Literal(lit)) = buf.next() {
                    let s = lit.to_string();
                    let value = if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
                        s[1..s.len() - 1].to_string()
                    } else {
                        s
                    };
                    nodes.push(JsxNode::Text(JsxText { value }));
                }
            }
            _ => break,
        }
    }
    Ok(nodes)
}

fn parse_element(buf: &mut TokenBuf) -> Result<JsxNode> {
    expect_punct(buf, '<')?;

    let tag = expect_ident(buf)?;

    let props = parse_props(buf)?;

    let self_closing = if buf.peek_is_punct('/') {
        buf.next();
        expect_punct(buf, '>')?;
        true
    } else if buf.peek_is_punct('>') {
        buf.next();
        false
    } else {
        return Err(Error::new(
            proc_macro2::Span::call_site(),
            format!("expected '>' or '/>' after tag {}", tag),
        ));
    };

    if self_closing {
        return Ok(JsxNode::Element(JsxElement {
            tag,
            props,
            children: Vec::new(),
            self_closing: true,
        }));
    }

    let children = parse_children(buf, &tag)?;

    Ok(JsxNode::Element(JsxElement {
        tag,
        props,
        children,
        self_closing: false,
    }))
}

fn parse_props(buf: &mut TokenBuf) -> Result<Vec<JsxProp>> {
    let mut props = Vec::new();
    loop {
        if buf.peek_is_punct('>') || buf.peek_is_punct('/') {
            break;
        }
        if buf.peek_is_ident() {
            let key = expect_ident(buf)?;

            let value = if buf.peek_is_punct('=') {
                buf.next();
                if buf.peek_is_literal() {
                    if let Some(TokenTree::Literal(lit)) = buf.next() {
                        let s = lit.to_string();
                        let val = if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
                            s[1..s.len() - 1].to_string()
                        } else {
                            s
                        };
                        PropValue::Str(val)
                    } else {
                        PropValue::Bool
                    }
                } else if matches!(buf.peek(), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace)
                {
                    if let Some(TokenTree::Group(g)) = buf.next() {
                        PropValue::Expr(g.stream())
                    } else {
                        PropValue::Bool
                    }
                } else {
                    let mut tokens = proc_macro2::TokenStream::new();
                    let mut depth = 0usize;
                    loop {
                        if buf.peek_is_punct('(') {
                            depth += 1;
                        } else if buf.peek_is_punct(')') {
                            if depth == 0 {
                                break;
                            }
                            depth -= 1;
                        } else if depth == 0
                            && (buf.peek_is_punct(',')
                                || buf.peek_is_punct('>')
                                || buf.peek_is_punct('/'))
                        {
                            break;
                        }
                        match buf.next() {
                            Some(tt) => tokens.extend(std::iter::once(tt)),
                            None => break,
                        }
                    }
                    PropValue::Expr(tokens)
                }
            } else {
                PropValue::Bool
            };

            props.push(JsxProp { key, value });
            if buf.peek_is_punct(',') {
                buf.next();
            }
        } else if matches!(buf.peek(), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace)
        {
            if let Some(TokenTree::Group(g)) = buf.next() {
                let key = format!("spread_{}", props.len());
                props.push(JsxProp {
                    key,
                    value: PropValue::Expr(g.stream()),
                });
            }
        } else {
            break;
        }
    }
    Ok(props)
}

fn parse_children(buf: &mut TokenBuf, parent_tag: &str) -> Result<Vec<JsxNode>> {
    let mut children = Vec::new();
    loop {
        match buf.peek() {
            None => break,
            Some(TokenTree::Punct(p)) if p.as_char() == '<' => {
                if buf.is_close_tag_ahead(parent_tag) {
                    consume_close_tag(buf, parent_tag)?;
                    break;
                }
                children.push(parse_element(buf)?);
            }
            Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace => {
                if let Some(TokenTree::Group(g)) = buf.next() {
                    children.push(JsxNode::Expr(JsxExpr { value: g.stream() }));
                }
            }
            Some(TokenTree::Literal(_)) => {
                if let Some(TokenTree::Literal(lit)) = buf.next() {
                    let s = lit.to_string();
                    let value = if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
                        s[1..s.len() - 1].to_string()
                    } else {
                        s
                    };
                    children.push(JsxNode::Text(JsxText { value }));
                }
            }
            Some(TokenTree::Punct(p)) if p.as_char() == '{' => {
                let mut brace_depth = 0usize;
                let mut tokens = proc_macro2::TokenStream::new();
                loop {
                    match buf.next() {
                        Some(TokenTree::Punct(p)) if p.as_char() == '{' => {
                            brace_depth += 1;
                            tokens.extend(std::iter::once(TokenTree::Punct(p)));
                        }
                        Some(TokenTree::Punct(p)) if p.as_char() == '}' => {
                            brace_depth -= 1;
                            if brace_depth == 0 {
                                break;
                            }
                            tokens.extend(std::iter::once(TokenTree::Punct(p)));
                        }
                        Some(tt) => {
                            tokens.extend(std::iter::once(tt));
                        }
                        None => break,
                    }
                }
                children.push(JsxNode::Expr(JsxExpr { value: tokens }));
            }
            _ => break,
        }
    }
    Ok(children)
}

fn consume_close_tag(buf: &mut TokenBuf, _tag: &str) -> Result<()> {
    expect_punct(buf, '<')?;
    expect_punct(buf, '/')?;
    let _close_tag = expect_ident(buf)?;
    expect_punct(buf, '>')?;
    Ok(())
}

fn expect_punct(buf: &mut TokenBuf, c: char) -> Result<()> {
    match buf.next() {
        Some(TokenTree::Punct(p)) if p.as_char() == c => Ok(()),
        other => Err(Error::new(
            proc_macro2::Span::call_site(),
            format!("expected '{}', got {:?}", c, other),
        )),
    }
}

fn expect_ident(buf: &mut TokenBuf) -> Result<String> {
    match buf.next() {
        Some(TokenTree::Ident(i)) => Ok(i.to_string()),
        other => Err(Error::new(
            proc_macro2::Span::call_site(),
            format!("expected identifier, got {:?}", other),
        )),
    }
}
