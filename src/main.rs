use std::{collections::HashMap, env, fs, process};

#[derive(Debug, Clone, PartialEq)]
enum Token { Let, Print, Ident(String), Int(i64), Str(String), Eq, Semi, Plus, Minus, Star, Slash, LParen, RParen, Eof }

#[derive(Debug, Clone)]
enum Expr { Int(i64), Str(String), Var(String), Binary(Box<Expr>, Op, Box<Expr>) }
#[derive(Debug, Clone, Copy)]
enum Op { Add, Sub, Mul, Div }
#[derive(Debug)]
enum Stmt { Let(String, Expr), Print(Expr) }

struct Lexer { chars: Vec<char>, pos: usize }
impl Lexer {
    fn new(s: &str) -> Self { Self { chars: s.chars().collect(), pos: 0 } }
    fn peek(&self) -> Option<char> { self.chars.get(self.pos).copied() }
    fn bump(&mut self) -> Option<char> { let c=self.peek(); if c.is_some(){self.pos+=1;} c }
    fn tokens(&mut self) -> Result<Vec<Token>, String> {
        let mut out=Vec::new();
        while let Some(c)=self.peek() {
            if c.is_whitespace(){self.bump();continue}
            if c.is_ascii_digit(){let mut n=String::new();while self.peek().is_some_and(|x|x.is_ascii_digit()){n.push(self.bump().unwrap());}out.push(Token::Int(n.parse().map_err(|_|"integer literal out of range")?));continue}
            if c.is_ascii_alphabetic()||c=='_' {let mut s=String::new();while self.peek().is_some_and(|x|x.is_ascii_alphanumeric()||x=='_'){s.push(self.bump().unwrap());}out.push(match s.as_str(){"let"=>Token::Let,"print"=>Token::Print,_=>Token::Ident(s)});continue}
            if c=='"' {self.bump();let mut s=String::new();loop{match self.bump(){Some('"')=>break,Some('\\')=>match self.bump(){Some('n')=>s.push('\n'),Some('t')=>s.push('\t'),Some('"')=>s.push('"'),Some('\\')=>s.push('\\'),Some(x)=>return Err(format!("unsupported escape \\{x}")),None=>return Err("unterminated escape".into())},Some(x)=>s.push(x),None=>return Err("unterminated string".into())}}out.push(Token::Str(s));continue}
            self.bump();out.push(match c{'='=>Token::Eq,';'=>Token::Semi,'+'=>Token::Plus,'-'=>Token::Minus,'*'=>Token::Star,'/'=>Token::Slash,'('=>Token::LParen,')'=>Token::RParen,_=>return Err(format!("unexpected character {c:?}"))});
        }
        out.push(Token::Eof);Ok(out)
    }
}

struct Parser { t: Vec<Token>, p: usize }
impl Parser {
    fn new(t:Vec<Token>)->Self{Self{t,p:0}}
    fn peek(&self)->&Token{&self.t[self.p]}
    fn take(&mut self)->Token{let x=self.t[self.p].clone();self.p+=1;x}
    fn expect(&mut self,want:Token)->Result<(),String>{let got=self.take();if std::mem::discriminant(&got)==std::mem::discriminant(&want){Ok(())}else{Err(format!("expected {want:?}, got {got:?}"))}}
    fn program(&mut self)->Result<Vec<Stmt>,String>{let mut s=Vec::new();while *self.peek()!=Token::Eof{s.push(self.stmt()?);}Ok(s)}
    fn stmt(&mut self)->Result<Stmt,String>{match self.take(){Token::Let=>{let n=match self.take(){Token::Ident(n)=>n,x=>return Err(format!("expected identifier, got {x:?}"))};self.expect(Token::Eq)?;let e=self.expr(0)?;self.expect(Token::Semi)?;Ok(Stmt::Let(n,e))},Token::Print=>{self.expect(Token::LParen)?;let e=self.expr(0)?;self.expect(Token::RParen)?;self.expect(Token::Semi)?;Ok(Stmt::Print(e))},x=>Err(format!("expected let or print statement, got {x:?}"))}}
    fn expr(&mut self,min:u8)->Result<Expr,String>{let mut left=match self.take(){Token::Int(n)=>Expr::Int(n),Token::Str(s)=>Expr::Str(s),Token::Ident(n)=>Expr::Var(n),Token::LParen=>{let e=self.expr(0)?;self.expect(Token::RParen)?;e},Token::Minus=>{let rhs=self.expr(3)?;Expr::Binary(Box::new(Expr::Int(0)),Op::Sub,Box::new(rhs))},x=>return Err(format!("expected expression, got {x:?}"))};loop{let (prec,op)=match self.peek(){Token::Plus=>(1,Op::Add),Token::Minus=>(1,Op::Sub),Token::Star=>(2,Op::Mul),Token::Slash=>(2,Op::Div),_=>(0,Op::Add)};if prec==0||prec<min{break}self.take();let right=self.expr(prec+1)?;left=Expr::Binary(Box::new(left),op,Box::new(right));}Ok(left)}
}

#[derive(Debug,Clone)]
enum Value { Int(i64), Str(String) }
#[derive(Debug, Clone, Copy, PartialEq)]
enum StaticType { Int, Str }

fn infer_type(e: &Expr, env: &HashMap<String, StaticType>) -> Result<StaticType, String> {
    match e {
        Expr::Int(_) => Ok(StaticType::Int),
        Expr::Str(_) => Ok(StaticType::Str),
        Expr::Var(name) => env.get(name).copied().ok_or_else(|| format!("undefined variable '{name}'")),
        Expr::Binary(left, _, right) => {
            let left_type = infer_type(left, env)?;
            let right_type = infer_type(right, env)?;
            if left_type != StaticType::Int || right_type != StaticType::Int {
                return Err("arithmetic operators require integer operands".into());
            }
            Ok(StaticType::Int)
        }
    }
}

fn type_check(program: &[Stmt]) -> Result<(), String> {
    let mut env = HashMap::new();
    for statement in program {
        match statement {
            Stmt::Let(name, expression) => {
                if env.contains_key(name) {
                    return Err(format!("variable '{name}' is already defined"));
                }
                let ty = infer_type(expression, &env)?;
                env.insert(name.clone(), ty);
            }
            Stmt::Print(expression) => { infer_type(expression, &env)?; }
        }
    }
    Ok(())
}

fn eval(e:&Expr,env:&HashMap<String,Value>)->Result<Value,String>{match e{Expr::Int(n)=>Ok(Value::Int(*n)),Expr::Str(s)=>Ok(Value::Str(s.clone())),Expr::Var(n)=>env.get(n).cloned().ok_or_else(||format!("undefined variable '{n}'")),Expr::Binary(a,op,b)=>{let x=eval(a,env)?;let y=eval(b,env)?;match(x,y){(Value::Int(x),Value::Int(y))=>{let z=match op{Op::Add=>x.checked_add(y),Op::Sub=>x.checked_sub(y),Op::Mul=>x.checked_mul(y),Op::Div=>if y==0{return Err("division by zero".into())}else{x.checked_div(y)}}.ok_or("integer overflow")?;Ok(Value::Int(z))},_=>Err("arithmetic operators require integer operands".into())}}}}
fn parse_program(source: &str) -> Result<Vec<Stmt>, String> {
    let tokens = Lexer::new(source).tokens()?;
    Parser::new(tokens).program()
}

fn check(source: &str) -> Result<(), String> {
    let program = parse_program(source)?;
    type_check(&program)
}

fn run(source: &str) -> Result<(), String> {
    let program = parse_program(source)?;
    type_check(&program)?;
    let mut env = HashMap::new();
    for statement in program {
        match statement {
            Stmt::Let(name, expression) => {
                env.insert(name, eval(&expression, &env)?);
            }
            Stmt::Print(expression) => match eval(&expression, &env)? {
                Value::Int(number) => println!("{number}"),
                Value::Str(value) => println!("{value}"),
            },
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 || !matches!(args[1].as_str(), "run" | "check") {
        eprintln!("usage: uvil <run|check> <file.uv>");
        process::exit(2);
    }
    let source = fs::read_to_string(&args[2]).unwrap_or_else(|error| {
        eprintln!("{}: {error}", args[2]);
        process::exit(1)
    });
    let result = if args[1] == "check" {
        check(&source).map(|()| println!("ok"))
    } else {
        run(&source)
    };
    if let Err(error) = result {
        eprintln!("error: {error}");
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn arithmetic_precedence(){assert!(run("let x = 2 + 3 * 4; print(x);").is_ok());}
    #[test] fn strings_print(){assert!(run("print(\"hello\");").is_ok());}
    #[test] fn rejects_undefined(){assert!(run("print(missing);").is_err());}
    #[test] fn rejects_division_by_zero(){assert!(run("let x = 4 / 0; print(x);").is_err());}
    #[test] fn rejects_duplicate_binding(){assert!(run("let x = 1; let x = 2;").is_err());}
    #[test] fn rejects_bad_character(){assert!(run("print(@);").is_err());}
    #[test]
    fn evaluates_arithmetic_value() {
        let tokens = Lexer::new("let result = 2 + 3 * 4;").tokens().unwrap();
        let program = Parser::new(tokens).program().unwrap();
        let mut env = HashMap::new();
        if let Stmt::Let(_, expr) = &program[0] {
            assert!(matches!(eval(expr, &env).unwrap(), Value::Int(14)));
        } else { panic!("expected let statement"); }
        env.clear();
    }

    #[test]
    fn evaluates_negative_numbers() {
        let tokens = Lexer::new("let result = -7;").tokens().unwrap();
        let program = Parser::new(tokens).program().unwrap();
        let env = HashMap::new();
        if let Stmt::Let(_, expr) = &program[0] {
            assert!(matches!(eval(expr, &env).unwrap(), Value::Int(-7)));
        } else { panic!("expected let statement"); }
    }

    #[test]
    fn rejects_integer_overflow() {
        assert!(run("let x = 9223372036854775807 + 1; print(x);").is_err());
    }

    #[test]
    fn rejects_missing_semicolon() {
        assert!(run("let x = 1").is_err());
    }

    #[test]
    fn rejects_string_arithmetic() {
        assert!(run("let x = \"a\" + \"b\"; print(x);").is_err());
    }

    #[test]
    fn static_checker_accepts_well_typed_program() {
        assert!(check("let x = 2 + 3; print(x);").is_ok());
    }

    #[test]
    fn static_checker_rejects_string_arithmetic() {
        let error = check("let x = \"a\" + \"b\";").unwrap_err();
        assert!(error.contains("integer operands"));
    }

    #[test]
    fn static_checker_rejects_undefined_names() {
        assert!(check("print(unknown);").unwrap_err().contains("undefined variable"));
    }

    #[test]
    fn parses_escaped_strings() {
        assert!(run("print(\"line1\\nline2\");").is_ok());
    }

}
