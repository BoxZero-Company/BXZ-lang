use std::{collections::HashMap,fs,path::Path};
use crate::{lexer,parser::{self,Program,Stmt,Value}};
#[derive(Debug)]pub struct RuntimeError{pub message:String,pub line:usize}
impl std::fmt::Display for RuntimeError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{} (line {})",self.message,self.line)}}
impl std::error::Error for RuntimeError{}
pub fn compile(source:&str)->Result<Program,String>{let tokens=lexer::lex(source).map_err(|e|e.to_string())?;parser::parse(tokens).map_err(|e|e.to_string())}
pub fn check_file(path:&str)->Result<(),String>{let src=fs::read_to_string(path).map_err(|e|format!("cannot read '{}': {e}",path))?;compile(&src).map(|_|())}
pub fn run_file(path:&str)->Result<(),String>{let p=Path::new(path);if p.extension().and_then(|x|x.to_str())!=Some("bxz"){eprintln!("[BXZ] Warning: source file extension is not .bxz");}let src=fs::read_to_string(p).map_err(|e|format!("cannot read '{}': {e}",p.display()))?;let program=compile(&src)?;execute(&program)}
pub fn execute(program:&Program)->Result<(),String>{for unit in &program.units{let mut vars:HashMap<String,String>=HashMap::new();for stmt in &unit.body{match stmt{
 Stmt::Hold{name,value,line}=>{let v=resolve(value,&vars).map_err(|m|RuntimeError{message:m,line:*line}.to_string())?;vars.insert(name.clone(),v);},
 Stmt::Emit{value,line}=>{let v=resolve(value,&vars).map_err(|m|RuntimeError{message:m,line:*line}.to_string())?;println!("{v}");}
}}}Ok(())}
fn resolve(v:&Value,vars:&HashMap<String,String>)->Result<String,String>{match v{Value::String(s)|Value::Number(s)=>Ok(s.clone()),Value::Variable(n)=>vars.get(n).cloned().ok_or_else(||format!("undefined variable '{n}'"))}}
#[cfg(test)]mod tests{use super::*;#[test]fn undefined_variable_errors(){let p=compile("unit x\n emit << missing\nseal").unwrap();assert!(execute(&p).is_err());}}
