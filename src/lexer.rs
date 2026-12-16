#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind { Unit, Seal, Hold, Emit, Identifier(String), String(String), Number(String), Assign, Shift, Newline, Eof }
#[derive(Debug, Clone, PartialEq)]
pub struct Token { pub kind: TokenKind, pub line: usize, pub column: usize }
#[derive(Debug, Clone, PartialEq)]
pub struct LexError { pub message: String, pub line: usize, pub column: usize }
impl std::fmt::Display for LexError {
 fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"{} at {}:{}",self.message,self.line,self.column) }
}
impl std::error::Error for LexError {}
pub fn lex(source:&str)->Result<Vec<Token>,LexError>{
 let mut out=Vec::new();let mut chars=source.chars().peekable();let(mut line,mut col)=(1usize,1usize);
 while let Some(c)=chars.next(){match c{
 ' '| '\t'|'\r'=>col+=1,
 '\n'=>{out.push(Token{kind:TokenKind::Newline,line,column:col});line+=1;col=1;}
 '#'=>while let Some(&n)=chars.peek(){if n=='\n'{break;}chars.next();col+=1;},
 ':'=>{let start=col;if chars.peek()==Some(&'='){chars.next();col+=2;out.push(Token{kind:TokenKind::Assign,line,column:start});}else{return Err(LexError{message:"expected ':='".into(),line,column:col});}},
 '<'=>{let start=col;if chars.peek()==Some(&'<'){chars.next();col+=2;out.push(Token{kind:TokenKind::Shift,line,column:start});}else{return Err(LexError{message:"expected '<<'".into(),line,column:col});}},
 '"'=>{let start=col;col+=1;let mut s=String::new();let mut closed=false;while let Some(n)=chars.next(){col+=1;match n{
 '"'=>{closed=true;break;},'\n'=>return Err(LexError{message:"newline in string literal".into(),line,column:col}),
 '\\'=>match chars.next(){Some('n')=>{s.push('\n');col+=1},Some('r')=>{s.push('\r');col+=1},Some('t')=>{s.push('\t');col+=1},Some('"')=>{s.push('"');col+=1},Some('\\')=>{s.push('\\');col+=1},Some(x)=>{s.push(x);col+=1},None=>return Err(LexError{message:"unterminated escape sequence".into(),line,column:col})},
 x=>s.push(x)}}if !closed{return Err(LexError{message:"unterminated string literal".into(),line,column:start});}out.push(Token{kind:TokenKind::String(s),line,column:start});},
 n if n.is_ascii_digit()=>{let start=col;let mut s=n.to_string();col+=1;let mut dots=0;while let Some(&x)=chars.peek(){if x.is_ascii_digit()||x=='.'{if x=='.'{dots+=1;if dots>1{return Err(LexError{message:"invalid numeric literal".into(),line,column:col});}}s.push(x);chars.next();col+=1;}else{break;}}if s.ends_with('.'){return Err(LexError{message:"number cannot end with '.'".into(),line,column:col});}out.push(Token{kind:TokenKind::Number(s),line,column:start});},
 a if a.is_ascii_alphabetic()||a=='_'=>{let start=col;let mut s=a.to_string();col+=1;while let Some(&x)=chars.peek(){if x.is_ascii_alphanumeric()||x=='_'{s.push(x);chars.next();col+=1;}else{break;}}let kind=match s.as_str(){"unit"=>TokenKind::Unit,"seal"=>TokenKind::Seal,"hold"=>TokenKind::Hold,"emit"=>TokenKind::Emit,_=>TokenKind::Identifier(s)};out.push(Token{kind,line,column:start});},
 x=>return Err(LexError{message:format!("unexpected character '{x}'"),line,column:col}),
 }}
 out.push(Token{kind:TokenKind::Eof,line,column:col});Ok(out)
}
#[cfg(test)]mod tests{use super::*;#[test]fn basic(){assert!(lex("unit main\n emit << \"ok\"\nseal").is_ok());}#[test]fn bad_string(){assert!(lex("unit x\n emit << \"bad").is_err());}#[test]fn bad_char(){assert!(lex("@").is_err());}}
