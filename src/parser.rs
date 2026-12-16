use crate::lexer::{Token,TokenKind};
#[derive(Debug,Clone)]pub struct Program{pub units:Vec<Unit>}
#[derive(Debug,Clone)]pub struct Unit{pub name:String,pub body:Vec<Stmt>,pub line:usize}
#[derive(Debug,Clone)]pub enum Value{String(String),Number(String),Variable(String)}
#[derive(Debug,Clone)]pub enum Stmt{Hold{name:String,value:Value,line:usize},Emit{value:Value,line:usize}}
#[derive(Debug,Clone)]pub struct ParseError{pub message:String,pub line:usize,pub column:usize}
impl std::fmt::Display for ParseError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{} at {}:{}",self.message,self.line,self.column)}}
impl std::error::Error for ParseError{}
fn fail(msg:&str,t:&Token)->ParseError{ParseError{message:msg.into(),line:t.line,column:t.column}}
fn skip(t:&[Token],i:&mut usize){while matches!(t.get(*i).map(|x|&x.kind),Some(TokenKind::Newline)){*i+=1;}}
fn value(t:&[Token],i:&mut usize,msg:&str)->Result<Value,ParseError>{let x=t.get(*i).ok_or(ParseError{message:msg.into(),line:1,column:1})?;let v=match &x.kind{TokenKind::String(s)=>Value::String(s.clone()),TokenKind::Number(n)=>Value::Number(n.clone()),TokenKind::Identifier(n)=>Value::Variable(n.clone()),_=>return Err(fail(msg,x))};*i+=1;Ok(v)}
pub fn parse(t:Vec<Token>)->Result<Program,ParseError>{
 let mut i=0;let mut units=Vec::new();
 loop{skip(&t,&mut i);let Some(tok)=t.get(i)else{break};match &tok.kind{
 TokenKind::Eof=>break,TokenKind::Unit=>{let start=tok.clone();i+=1;
 let name=match t.get(i){Some(Token{kind:TokenKind::Identifier(s),..})=>s.clone(),Some(x)=>return Err(fail("expected unit name",x)),None=>return Err(fail("expected unit name",&start))};i+=1;
 if !matches!(t.get(i).map(|x|&x.kind),Some(TokenKind::Newline)){return Err(fail("expected newline after unit declaration",t.get(i).unwrap_or(&start)));}skip(&t,&mut i);
 let mut body=Vec::new();let mut sealed=false;
 loop{let x=t.get(i).ok_or_else(||fail("unexpected end; expected 'seal'",&start))?;match &x.kind{
 TokenKind::Newline=>i+=1,TokenKind::Seal=>{i+=1;sealed=true;break;},
 TokenKind::Hold=>{let line=x.line;i+=1;let var=match t.get(i){Some(Token{kind:TokenKind::Identifier(s),..})=>s.clone(),Some(y)=>return Err(fail("expected variable name after 'hold'",y)),None=>return Err(fail("expected variable name",x))};i+=1;
 if !matches!(t.get(i).map(|y|&y.kind),Some(TokenKind::Assign)){return Err(fail("expected ':=' after variable name",t.get(i).unwrap_or(x)));}i+=1;let val=value(&t,&mut i,"expected value after ':='")?;body.push(Stmt::Hold{name:var,value:val,line});},
 TokenKind::Emit=>{let line=x.line;i+=1;if !matches!(t.get(i).map(|y|&y.kind),Some(TokenKind::Shift)){return Err(fail("expected '<<' after 'emit'",t.get(i).unwrap_or(x)));}i+=1;let val=value(&t,&mut i,"expected value after '<<'")?;body.push(Stmt::Emit{value:val,line});},
 TokenKind::Eof=>return Err(fail("unexpected end; expected 'seal'",x)),_=>return Err(fail("expected 'hold', 'emit', or 'seal'",x)),
 }
 if matches!(t.get(i).map(|y|&y.kind),Some(TokenKind::Newline)){skip(&t,&mut i);}else if !matches!(t.get(i).map(|y|&y.kind),Some(TokenKind::Seal|TokenKind::Eof)){return Err(fail("unexpected token after statement",&t[i]));}
 }
 if !sealed{return Err(fail("unit is missing 'seal'",&start));}units.push(Unit{name,body,line:start.line});
 },_=>return Err(fail("expected 'unit' declaration",tok)),
 }}
 if units.is_empty(){return Err(ParseError{message:"program must contain at least one unit".into(),line:1,column:1});}
 let mut names=std::collections::HashSet::new();for u in &units{if !names.insert(&u.name){return Err(ParseError{message:format!("duplicate unit '{}'",u.name),line:u.line,column:1});}}
 Ok(Program{units})
}
#[cfg(test)]mod tests{use super::*;#[test]fn parses(){let t=crate::lexer::lex("unit main\n hold x := \"BXZ\"\n emit << x\nseal").unwrap();assert_eq!(parse(t).unwrap().units.len(),1);}#[test]fn missing_seal(){let t=crate::lexer::lex("unit main\n emit << 1").unwrap();assert!(parse(t).is_err());}#[test]fn empty_rejected(){let t=crate::lexer::lex("# hi").unwrap();assert!(parse(t).is_err());}}
