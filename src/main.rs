use std::{collections::HashMap, env, fs, process};

#[derive(Debug, Clone, PartialEq)]
enum Token { Let, Print, Invariant, Ident(String), Int(i64), Str(String), Eq, Semi, Plus, Minus, Star, Slash, LParen, RParen, Eof }

#[derive(Debug, Clone)]
enum Expr { Int(i64), Str(String), Var(String), Binary(Box<Expr>, Op, Box<Expr>) }
#[derive(Debug, Clone, Copy, PartialEq)]
enum Op { Add, Sub, Mul, Div }
#[derive(Debug)]
enum Stmt { Let(String, Expr), Print(Expr), Invariant(Expr) }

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
            if c.is_ascii_alphabetic()||c=='_' {let mut s=String::new();while self.peek().is_some_and(|x|x.is_ascii_alphanumeric()||x=='_'){s.push(self.bump().unwrap());}out.push(match s.as_str(){"let"=>Token::Let,"print"=>Token::Print,"invariant"=>Token::Invariant,_=>Token::Ident(s)});continue}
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
    fn stmt(&mut self)->Result<Stmt,String>{match self.take(){Token::Let=>{let n=match self.take(){Token::Ident(n)=>n,x=>return Err(format!("expected identifier, got {x:?}"))};self.expect(Token::Eq)?;let e=self.expr(0)?;self.expect(Token::Semi)?;Ok(Stmt::Let(n,e))},Token::Print=>{self.expect(Token::LParen)?;let e=self.expr(0)?;self.expect(Token::RParen)?;self.expect(Token::Semi)?;Ok(Stmt::Print(e))},Token::Invariant=>{self.expect(Token::LParen)?;let e=self.expr(0)?;self.expect(Token::RParen)?;self.expect(Token::Semi)?;Ok(Stmt::Invariant(e))},x=>Err(format!("expected let or print statement, got {x:?}"))}}
    fn expr(&mut self,min:u8)->Result<Expr,String>{let mut left=match self.take(){Token::Int(n)=>Expr::Int(n),Token::Str(s)=>Expr::Str(s),Token::Ident(n)=>Expr::Var(n),Token::LParen=>{let e=self.expr(0)?;self.expect(Token::RParen)?;e},Token::Minus=>{let rhs=self.expr(3)?;Expr::Binary(Box::new(Expr::Int(0)),Op::Sub,Box::new(rhs))},x=>return Err(format!("expected expression, got {x:?}"))};loop{let (prec,op)=match self.peek(){Token::Plus=>(1,Op::Add),Token::Minus=>(1,Op::Sub),Token::Star=>(2,Op::Mul),Token::Slash=>(2,Op::Div),_=>(0,Op::Add)};if prec==0||prec<min{break}self.take();let right=self.expr(prec+1)?;left=Expr::Binary(Box::new(left),op,Box::new(right));}Ok(left)}
}

#[derive(Debug,Clone, PartialEq)]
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


#[cfg(test)]
fn eval(e:&Expr,env:&HashMap<String,Value>)->Result<Value,String>{match e{Expr::Int(n)=>Ok(Value::Int(*n)),Expr::Str(s)=>Ok(Value::Str(s.clone())),Expr::Var(n)=>env.get(n).cloned().ok_or_else(||format!("undefined variable '{n}'")),Expr::Binary(a,op,b)=>{let x=eval(a,env)?;let y=eval(b,env)?;match(x,y){(Value::Int(x),Value::Int(y))=>{let z=match op{Op::Add=>x.checked_add(y),Op::Sub=>x.checked_sub(y),Op::Mul=>x.checked_mul(y),Op::Div=>if y==0{return Err("division by zero".into())}else{x.checked_div(y)}}.ok_or("integer overflow")?;Ok(Value::Int(z))},_=>Err("arithmetic operators require integer operands".into())}}}}
fn parse_program(source: &str) -> Result<Vec<Stmt>, String> {
    let tokens = Lexer::new(source).tokens()?;
    Parser::new(tokens).program()
}


#[derive(Debug, Clone)]
enum IrExprKind {
    Int(i64),
    Str(String),
    Load(String),
    Binary(Box<IrExpr>, Op, Box<IrExpr>),
}

#[derive(Debug, Clone)]
struct IrExpr {
    ty: StaticType,
    kind: IrExprKind,
}

#[derive(Debug, Clone)]
enum IrStmt {
    Let(String, IrExpr),
    Print(IrExpr),
    Invariant(IrExpr),
}

#[derive(Debug, Clone)]
struct TypedIr {
    version: u32,
    statements: Vec<IrStmt>,
}

fn lower_expr(expression: &Expr, env: &HashMap<String, StaticType>) -> Result<IrExpr, String> {
    let ty = infer_type(expression, env)?;
    let kind = match expression {
        Expr::Int(value) => IrExprKind::Int(*value),
        Expr::Str(value) => IrExprKind::Str(value.clone()),
        Expr::Var(name) => IrExprKind::Load(name.clone()),
        Expr::Binary(left, op, right) => IrExprKind::Binary(
            Box::new(lower_expr(left, env)?),
            *op,
            Box::new(lower_expr(right, env)?),
        ),
    };
    Ok(IrExpr { ty, kind })
}

fn lower_to_ir(program: &[Stmt]) -> Result<TypedIr, String> {
    let mut types = HashMap::new();
    let mut statements = Vec::new();
    for statement in program {
        match statement {
            Stmt::Let(name, expression) => {
                if types.contains_key(name) {
                    return Err(format!("variable '{name}' is already defined"));
                }
                let lowered = lower_expr(expression, &types)?;
                types.insert(name.clone(), lowered.ty);
                statements.push(IrStmt::Let(name.clone(), lowered));
            }
            Stmt::Print(expression) => {
                statements.push(IrStmt::Print(lower_expr(expression, &types)?));
            }
            Stmt::Invariant(expression) => {
                let lowered = lower_expr(expression, &types)?;
                if lowered.ty != StaticType::Int { return Err("invariant expression must have type Int".into()); }
                statements.push(IrStmt::Invariant(lowered));
            }
        }
    }
    Ok(TypedIr { version: 1, statements })
}

fn verify_ir_expr(expression: &IrExpr, env: &HashMap<String, StaticType>) -> Result<(), String> {
    match &expression.kind {
        IrExprKind::Int(_) if expression.ty == StaticType::Int => Ok(()),
        IrExprKind::Str(_) if expression.ty == StaticType::Str => Ok(()),
        IrExprKind::Load(name) => {
            let actual = env.get(name).ok_or_else(|| format!("IR load of undefined variable '{name}'"))?;
            if *actual == expression.ty { Ok(()) } else {
                Err(format!("IR type mismatch for variable '{name}'"))
            }
        }
        IrExprKind::Binary(left, _, right) => {
            verify_ir_expr(left, env)?;
            verify_ir_expr(right, env)?;
            if left.ty == StaticType::Int && right.ty == StaticType::Int
                && expression.ty == StaticType::Int {
                Ok(())
            } else {
                Err("IR arithmetic instruction has invalid operand or result type".into())
            }
        }
        _ => Err("IR constant has an invalid declared type".into()),
    }
}

fn verify_ir(ir: &TypedIr) -> Result<(), String> {
    if ir.version != 1 {
        return Err(format!("unsupported typed IR version {}", ir.version));
    }
    let mut env = HashMap::new();
    for statement in &ir.statements {
        match statement {
            IrStmt::Let(name, expression) => {
                if env.contains_key(name) {
                    return Err(format!("IR redefines variable '{name}'"));
                }
                verify_ir_expr(expression, &env)?;
                env.insert(name.clone(), expression.ty);
            }
            IrStmt::Print(expression) => verify_ir_expr(expression, &env)?,
            IrStmt::Invariant(expression) => {
                verify_ir_expr(expression, &env)?;
                if expression.ty != StaticType::Int { return Err("IR invariant expression must have type Int".into()); }
            }
        }
    }
    Ok(())
}



#[derive(Debug, Clone, PartialEq)]
enum Instruction { PushInt(i64), PushStr(String), LoadLocal(u16), StoreLocal(u16), Add, Sub, Mul, Div, Print, CheckInvariant, Halt }

#[derive(Debug, Clone)]
struct Bytecode { version: u32, local_types: Vec<StaticType>, instructions: Vec<Instruction> }

fn emit_ir_expr(e: &IrExpr, slots: &HashMap<String,u16>, out: &mut Vec<Instruction>) -> Result<(),String> {
    match &e.kind {
        IrExprKind::Int(n) => out.push(Instruction::PushInt(*n)),
        IrExprKind::Str(v) => out.push(Instruction::PushStr(v.clone())),
        IrExprKind::Load(name) => out.push(Instruction::LoadLocal(*slots.get(name).ok_or_else(||format!("missing bytecode slot for '{name}'"))?)),
        IrExprKind::Binary(a,op,b) => {
            emit_ir_expr(a,slots,out)?; emit_ir_expr(b,slots,out)?;
            out.push(match op { Op::Add=>Instruction::Add, Op::Sub=>Instruction::Sub, Op::Mul=>Instruction::Mul, Op::Div=>Instruction::Div });
        }
    }
    Ok(())
}

fn compile_bytecode(ir: &TypedIr) -> Result<Bytecode,String> {
    verify_ir(ir)?;
    let mut slots=HashMap::new(); let mut local_types=Vec::new(); let mut instructions=Vec::new();
    for stmt in &ir.statements {
        match stmt {
            IrStmt::Let(name,e) => {
                emit_ir_expr(e,&slots,&mut instructions)?;
                let slot=u16::try_from(local_types.len()).map_err(|_|"too many locals for bytecode v1")?;
                slots.insert(name.clone(),slot); local_types.push(e.ty); instructions.push(Instruction::StoreLocal(slot));
            }
            IrStmt::Print(e) => { emit_ir_expr(e,&slots,&mut instructions)?; instructions.push(Instruction::Print); }
            IrStmt::Invariant(e) => { emit_ir_expr(e,&slots,&mut instructions)?; instructions.push(Instruction::CheckInvariant); }
        }
    }
    instructions.push(Instruction::Halt);
    Ok(Bytecode{version:1,local_types,instructions})
}

fn verify_bytecode(bc: &Bytecode) -> Result<(),String> {
    if bc.version!=1 { return Err(format!("unsupported bytecode version {}",bc.version)); }
    if bc.instructions.last()!=Some(&Instruction::Halt) { return Err("bytecode must end in Halt".into()); }
    let mut stack:Vec<StaticType>=Vec::new();
    let mut initialized=vec![false;bc.local_types.len()];
    let mut halted=false;
    for (pc,ins) in bc.instructions.iter().enumerate() {
        if halted { return Err(format!("instruction after Halt at pc {pc}")); }
        match ins {
            Instruction::PushInt(_)=>stack.push(StaticType::Int),
            Instruction::PushStr(_)=>stack.push(StaticType::Str),
            Instruction::LoadLocal(slot)=>{
                let i=usize::from(*slot);
                let ty=*bc.local_types.get(i).ok_or_else(||format!("invalid local slot {slot} at pc {pc}"))?;
                if !initialized[i] { return Err(format!("load from uninitialized local {slot} at pc {pc}")); }
                stack.push(ty);
            }
            Instruction::StoreLocal(slot)=>{
                let i=usize::from(*slot);
                let ty=*bc.local_types.get(i).ok_or_else(||format!("invalid local slot {slot} at pc {pc}"))?;
                let actual=stack.pop().ok_or_else(||format!("stack underflow at pc {pc}"))?;
                if actual!=ty { return Err(format!("store type mismatch for local {slot} at pc {pc}")); }
                if initialized[i] { return Err(format!("local {slot} stored more than once")); }
                initialized[i]=true;
            }
            Instruction::Add|Instruction::Sub|Instruction::Mul|Instruction::Div=>{
                let rhs=stack.pop().ok_or_else(||format!("stack underflow at pc {pc}"))?;
                let lhs=stack.pop().ok_or_else(||format!("stack underflow at pc {pc}"))?;
                if lhs!=StaticType::Int||rhs!=StaticType::Int { return Err(format!("arithmetic type error at pc {pc}")); }
                stack.push(StaticType::Int);
            }
            Instruction::Print|Instruction::CheckInvariant=>{
                let actual=stack.pop().ok_or_else(||format!("stack underflow at pc {pc}"))?;
                if matches!(ins, Instruction::CheckInvariant) && actual!=StaticType::Int { return Err(format!("invariant requires Int at pc {pc}")); }
            }
            Instruction::Halt=>{
                if !stack.is_empty() { return Err("non-empty stack at Halt".into()); }
                if initialized.iter().any(|x|!x) { return Err("declared local is uninitialized".into()); }
                halted=true;
            }
        }
    }
    if !halted { return Err("missing Halt instruction".into()); }
    Ok(())
}

#[derive(Debug, Clone, Copy)]
struct RuntimeConfig {
    max_instructions: usize,
    max_stack_depth: usize,
    max_locals: usize,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self { max_instructions: 100_000, max_stack_depth: 1_024, max_locals: 4_096 }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum RuntimeError {
    InvalidBytecode(String),
    InstructionBudgetExceeded { pc: usize, limit: usize },
    StackLimitExceeded { pc: usize, limit: usize },
    LocalLimitExceeded { count: usize, limit: usize },
    DivisionByZero { pc: usize },
    IntegerOverflow { pc: usize },
    InvariantFailed { pc: usize },
    InternalInvariant { pc: usize, message: String },
}

impl std::fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidBytecode(message) => write!(f, "invalid bytecode: {message}"),
            Self::InstructionBudgetExceeded { pc, limit } => write!(f, "instruction budget exceeded at pc {pc} (limit {limit})"),
            Self::StackLimitExceeded { pc, limit } => write!(f, "stack depth limit exceeded at pc {pc} (limit {limit})"),
            Self::LocalLimitExceeded { count, limit } => write!(f, "local count {count} exceeds limit {limit}"),
            Self::DivisionByZero { pc } => write!(f, "division by zero at pc {pc}"),
            Self::IntegerOverflow { pc } => write!(f, "integer overflow at pc {pc}"),
            Self::InvariantFailed { pc } => write!(f, "invariant failed at pc {pc}"),
            Self::InternalInvariant { pc, message } => write!(f, "runtime invariant failed at pc {pc}: {message}"),
        }
    }
}

fn push_runtime(stack: &mut Vec<Value>, value: Value, pc: usize, config: RuntimeConfig) -> Result<(), RuntimeError> {
    if stack.len() >= config.max_stack_depth {
        return Err(RuntimeError::StackLimitExceeded { pc, limit: config.max_stack_depth });
    }
    stack.push(value);
    Ok(())
}

fn execute_bytecode_with_config(bc: &Bytecode, config: RuntimeConfig) -> Result<Vec<Value>, RuntimeError> {
    verify_bytecode(bc).map_err(RuntimeError::InvalidBytecode)?;
    if bc.local_types.len() > config.max_locals {
        return Err(RuntimeError::LocalLimitExceeded { count: bc.local_types.len(), limit: config.max_locals });
    }
    let mut stack: Vec<Value> = Vec::new();
    let mut locals: Vec<Option<Value>> = vec![None; bc.local_types.len()];
    let mut output = Vec::new();
    for (pc, ins) in bc.instructions.iter().enumerate() {
        if pc >= config.max_instructions {
            return Err(RuntimeError::InstructionBudgetExceeded { pc, limit: config.max_instructions });
        }
        match ins {
            Instruction::PushInt(n) => push_runtime(&mut stack, Value::Int(*n), pc, config)?,
            Instruction::PushStr(v) => push_runtime(&mut stack, Value::Str(v.clone()), pc, config)?,
            Instruction::LoadLocal(slot) => {
                let value = locals.get(usize::from(*slot)).and_then(Clone::clone)
                    .ok_or_else(|| RuntimeError::InternalInvariant { pc, message: format!("uninitialized or invalid local {slot}") })?;
                push_runtime(&mut stack, value, pc, config)?;
            }
            Instruction::StoreLocal(slot) => {
                let value = stack.pop().ok_or_else(|| RuntimeError::InternalInvariant { pc, message: "stack underflow during store".into() })?;
                let local = locals.get_mut(usize::from(*slot))
                    .ok_or_else(|| RuntimeError::InternalInvariant { pc, message: format!("invalid local slot {slot}") })?;
                *local = Some(value);
            }
            Instruction::Add | Instruction::Sub | Instruction::Mul | Instruction::Div => {
                let rhs = stack.pop().ok_or_else(|| RuntimeError::InternalInvariant { pc, message: "stack underflow at right operand".into() })?;
                let lhs = stack.pop().ok_or_else(|| RuntimeError::InternalInvariant { pc, message: "stack underflow at left operand".into() })?;
                let (Value::Int(x), Value::Int(y)) = (lhs, rhs) else {
                    return Err(RuntimeError::InternalInvariant { pc, message: "verified arithmetic received non-integer".into() });
                };
                let result = match ins {
                    Instruction::Add => x.checked_add(y),
                    Instruction::Sub => x.checked_sub(y),
                    Instruction::Mul => x.checked_mul(y),
                    Instruction::Div if y == 0 => return Err(RuntimeError::DivisionByZero { pc }),
                    Instruction::Div => x.checked_div(y),
                    _ => unreachable!(),
                }.ok_or(RuntimeError::IntegerOverflow { pc })?;
                push_runtime(&mut stack, Value::Int(result), pc, config)?;
            }
            Instruction::Print => output.push(stack.pop().ok_or_else(|| RuntimeError::InternalInvariant {
                pc, message: "stack underflow during print".into()
            })?),
            Instruction::CheckInvariant => {
                let value=stack.pop().ok_or_else(|| RuntimeError::InternalInvariant { pc, message: "stack underflow during invariant".into() })?;
                match value { Value::Int(n) if n != 0 => {}, Value::Int(_) => return Err(RuntimeError::InvariantFailed { pc }),
                    _ => return Err(RuntimeError::InternalInvariant { pc, message: "verified invariant received non-integer".into() }) }
            }
            Instruction::Halt => break,
        }
    }
    Ok(output)
}

fn execute_bytecode(bc: &Bytecode) -> Result<Vec<Value>, RuntimeError> {
    execute_bytecode_with_config(bc, RuntimeConfig::default())
}

fn check(source: &str) -> Result<(), String> {
    let program = parse_program(source)?;
    let ir = lower_to_ir(&program)?;
    verify_ir(&ir)
}

fn run(source: &str) -> Result<(), String> {
    let program = parse_program(source)?;
    let ir = lower_to_ir(&program)?;
    let bytecode = compile_bytecode(&ir)?;
    for value in execute_bytecode(&bytecode).map_err(|error| error.to_string())? {
        match value { Value::Int(n)=>println!("{n}"), Value::Str(v)=>println!("{v}") }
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

    #[test]
    fn typed_ir_lowering_and_verification_accepts_valid_program() {
        let program = parse_program("let n = 6 * 7; print(n);").unwrap();
        let ir = lower_to_ir(&program).unwrap();
        assert_eq!(ir.version, 1);
        assert!(verify_ir(&ir).is_ok());
    }

    #[test]
    fn typed_ir_verifier_rejects_undefined_load() {
        let ir = TypedIr {
            version: 1,
            statements: vec![IrStmt::Print(IrExpr {
                ty: StaticType::Int,
                kind: IrExprKind::Load("missing".into()),
            })],
        };
        assert!(verify_ir(&ir).unwrap_err().contains("undefined variable"));
    }

    #[test]
    fn typed_ir_verifier_rejects_mismatched_arithmetic_types() {
        let ir = TypedIr {
            version: 1,
            statements: vec![IrStmt::Print(IrExpr {
                ty: StaticType::Int,
                kind: IrExprKind::Binary(
                    Box::new(IrExpr { ty: StaticType::Str, kind: IrExprKind::Str("x".into()) }),
                    Op::Add,
                    Box::new(IrExpr { ty: StaticType::Int, kind: IrExprKind::Int(1) }),
                ),
            })],
        };
        assert!(verify_ir(&ir).unwrap_err().contains("invalid operand"));
    }

    #[test]
    fn typed_ir_verifier_rejects_unknown_version() {
        let ir = TypedIr { version: 99, statements: vec![] };
        assert!(verify_ir(&ir).unwrap_err().contains("unsupported typed IR version"));
    }


    #[test]
    fn bytecode_compiler_emits_versioned_program() {
        let ast=parse_program("let x = 2 + 3 * 4; print(x);").unwrap();
        let ir=lower_to_ir(&ast).unwrap();
        let bc=compile_bytecode(&ir).unwrap();
        assert_eq!(bc.version,1);
        assert_eq!(bc.instructions.last(),Some(&Instruction::Halt));
        assert!(verify_bytecode(&bc).is_ok());
    }

    #[test]
    fn bytecode_vm_executes_arithmetic_and_strings() {
        let ast=parse_program("let x = (8 - 2) * 3; print(x); print(\"done\");").unwrap();
        let ir=lower_to_ir(&ast).unwrap();
        let bc=compile_bytecode(&ir).unwrap();
        assert_eq!(execute_bytecode(&bc).unwrap(),vec![Value::Int(18),Value::Str("done".into())]);
    }

    #[test]
    fn bytecode_verifier_rejects_uninitialized_local() {
        let bc=Bytecode{version:1,local_types:vec![StaticType::Int],instructions:vec![Instruction::LoadLocal(0),Instruction::Print,Instruction::Halt]};
        assert!(verify_bytecode(&bc).unwrap_err().contains("uninitialized"));
    }

    #[test]
    fn bytecode_verifier_rejects_stack_underflow() {
        let bc=Bytecode{version:1,local_types:vec![],instructions:vec![Instruction::Add,Instruction::Halt]};
        assert!(verify_bytecode(&bc).unwrap_err().contains("stack underflow"));
    }

    #[test]
    fn bytecode_verifier_rejects_invalid_local_slot() {
        let bc=Bytecode{version:1,local_types:vec![],instructions:vec![Instruction::LoadLocal(0),Instruction::Print,Instruction::Halt]};
        assert!(verify_bytecode(&bc).unwrap_err().contains("invalid local slot"));
    }

    #[test]
    fn bytecode_verifier_rejects_wrong_arithmetic_types() {
        let bc=Bytecode{version:1,local_types:vec![],instructions:vec![Instruction::PushStr("x".into()),Instruction::PushInt(1),Instruction::Add,Instruction::Print,Instruction::Halt]};
        assert!(verify_bytecode(&bc).unwrap_err().contains("arithmetic type error"));
    }

    #[test]
    fn bytecode_verifier_rejects_code_after_halt() {
        let bc=Bytecode{version:1,local_types:vec![],instructions:vec![Instruction::Halt,Instruction::Halt]};
        assert!(verify_bytecode(&bc).unwrap_err().contains("instruction after Halt"));
    }

    #[test]
    fn bytecode_vm_preserves_checked_overflow_behavior() {
        let ast=parse_program("print(9223372036854775807 + 1);").unwrap();
        let ir=lower_to_ir(&ast).unwrap();
        let bc=compile_bytecode(&ir).unwrap();
        assert!(matches!(execute_bytecode(&bc), Err(RuntimeError::IntegerOverflow { .. })));
    }

    #[test]
    fn runtime_enforces_instruction_budget() {
        let ir = lower_to_ir(&parse_program("print(1);").unwrap()).unwrap();
        let bc = compile_bytecode(&ir).unwrap();
        let config = RuntimeConfig { max_instructions: 1, ..RuntimeConfig::default() };
        assert!(matches!(execute_bytecode_with_config(&bc, config), Err(RuntimeError::InstructionBudgetExceeded { pc: 1, limit: 1 })));
    }

    #[test]
    fn runtime_enforces_stack_depth_limit() {
        let ir = lower_to_ir(&parse_program("print(1);").unwrap()).unwrap();
        let bc = compile_bytecode(&ir).unwrap();
        let config = RuntimeConfig { max_stack_depth: 0, ..RuntimeConfig::default() };
        assert!(matches!(execute_bytecode_with_config(&bc, config), Err(RuntimeError::StackLimitExceeded { pc: 0, limit: 0 })));
    }

    #[test]
    fn runtime_enforces_local_count_limit() {
        let ir = lower_to_ir(&parse_program("let a = 1; print(a);").unwrap()).unwrap();
        let bc = compile_bytecode(&ir).unwrap();
        let config = RuntimeConfig { max_locals: 0, ..RuntimeConfig::default() };
        assert!(matches!(execute_bytecode_with_config(&bc, config), Err(RuntimeError::LocalLimitExceeded { count: 1, limit: 0 })));
    }

    #[test]
    fn runtime_reports_division_by_zero_with_program_counter() {
        let ir = lower_to_ir(&parse_program("print(1 / 0);").unwrap()).unwrap();
        let bc = compile_bytecode(&ir).unwrap();
        assert!(matches!(execute_bytecode(&bc), Err(RuntimeError::DivisionByZero { .. })));
    }

    #[test]
    fn runtime_rejects_invalid_bytecode_before_execution() {
        let bc = Bytecode { version: 99, local_types: vec![], instructions: vec![Instruction::Halt] };
        assert!(matches!(execute_bytecode(&bc), Err(RuntimeError::InvalidBytecode(_))));
    }

    #[test]
    fn invariant_accepts_nonzero_integer_expression() {
        let ast=parse_program("invariant(2 + 3); print(7);").unwrap();
        let ir=lower_to_ir(&ast).unwrap();
        let bc=compile_bytecode(&ir).unwrap();
        assert_eq!(execute_bytecode(&bc).unwrap(), vec![Value::Int(7)]);
    }

    #[test]
    fn invariant_rejects_zero_at_runtime() {
        let ast=parse_program("invariant(1 - 1);").unwrap();
        let ir=lower_to_ir(&ast).unwrap();
        let bc=compile_bytecode(&ir).unwrap();
        assert!(matches!(execute_bytecode(&bc), Err(RuntimeError::InvariantFailed { .. })));
    }

    #[test]
    fn invariant_requires_integer_expression() {
        let ast=parse_program("invariant(\"nonempty\");").unwrap();
        assert!(lower_to_ir(&ast).unwrap_err().contains("invariant expression must have type Int"));
    }

    #[test]
    fn bytecode_verifier_rejects_string_invariant() {
        let bc=Bytecode { version:1, local_types:vec![], instructions:vec![Instruction::PushStr("x".into()),Instruction::CheckInvariant,Instruction::Halt] };
        assert!(verify_bytecode(&bc).unwrap_err().contains("invariant requires Int"));
    }

}
