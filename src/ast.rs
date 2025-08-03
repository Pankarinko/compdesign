// Structs

#[derive(Debug, Clone)]
pub struct Val<'a> {
    pub t: Type<'a>,
    pub name: &'a [u8],
}

#[derive(Debug, Clone)]
pub struct Struct<'a> {
    pub name: &'a [u8],
    pub fields: Vec<Val<'a>>,
}

#[derive(Debug, Clone)]
pub struct Function<'a> {
    pub t: Type<'a>,
    pub name: &'a [u8],
    pub params: Vec<Val<'a>>,
    pub cmds: Vec<Statement<'a>>,
}

// Enums

#[derive(Debug, Clone)]
pub enum Block<'a> {
    Block(Vec<Statement<'a>>),
}

impl<'a> Block<'a> {
    pub fn into_statements(self) -> Vec<Statement<'a>> {
        match self {
            Block::Block(statements) => statements,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Statement<'a> {
    Simp(Simp<'a>),
    Control(Box<Control<'a>>),
    Block(Block<'a>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Type<'a> {
    Int,
    Bool,
    Struct(&'a [u8]),
    Pointer(Box<Type<'a>>),
    Array(Box<Type<'a>>),
}

#[derive(Debug, Clone)]
pub enum Decl<'a> {
    Declare(Type<'a>, &'a [u8]),
    Assign((Type<'a>, &'a [u8], Exp<'a>)),
}
#[derive(Debug, Clone)]
pub enum Simp<'a> {
    Simp((Lvalue<'a>, Asnop, Exp<'a>)),
    Decl(Decl<'a>),
    Call(Call<'a>),
}

#[derive(Debug, Clone)]
pub enum Lvalue<'a> {
    Ident(&'a [u8]),
    SField((Box<Lvalue<'a>>, &'a [u8])),
    PField((Box<Lvalue<'a>>, &'a [u8])),
    Deref(Box<Lvalue<'a>>),
    ArrElem((Box<Lvalue<'a>>, Exp<'a>)),
}

#[derive(Debug, Clone)]
pub enum Control<'a> {
    If(Exp<'a>, Statement<'a>, Option<Statement<'a>>),
    While(Exp<'a>, Statement<'a>),
    For((Option<Simp<'a>>, Exp<'a>, Option<Simp<'a>>), Statement<'a>),
    Continue,
    Break,
    Return(Exp<'a>),
}

#[derive(Debug, Clone)]
pub enum Exp<'a> {
    True,
    False,
    Null,
    Intconst(i32),
    Ident(&'a [u8]),
    Arithmetic(Box<(Exp<'a>, Binop, Exp<'a>)>),
    Negative(Box<Exp<'a>>),
    Not(Box<Exp<'a>>),
    BitNot(Box<Exp<'a>>),
    Ternary(Box<(Exp<'a>, Exp<'a>, Exp<'a>)>),
    Call(Call<'a>),
    SField((Box<Exp<'a>>, &'a [u8])),
    PField((Box<Exp<'a>>, &'a [u8])),
    Deref(Box<Exp<'a>>),
    ArrElem(Box<(Exp<'a>, Exp<'a>)>),
}

#[derive(Debug, Clone)]
pub enum Binop {
    Plus,
    Minus,
    Div,
    Mult,
    Mod,
    LessThan,
    LessEqual,
    GreaterThan,
    GreaterEqual,
    Equals,
    NotEqual,
    And,
    Or,
    BitAnd,
    BitXor,
    BitOr,
    LShift,
    RShift,
}
#[derive(Debug, Clone)]
pub enum Asnop {
    APlus,
    AMinus,
    ADiv,
    AMult,
    AMod,
    Assign,
    ABitOr,
    ABitAnd,
    ABitXor,
    ALShift,
    ARShift,
}
#[derive(Debug, Clone)]
pub enum Program<'a> {
    Program(Vec<ProgramElem<'a>>),
}

impl<'a> Program<'a> {
    pub fn get_elems(&self) -> &Vec<ProgramElem<'a>> {
        match self {
            Program::Program(e) => e,
        }
    }
}

#[derive(Debug, Clone)]
pub enum ProgramElem<'a> {
    Struct(Struct<'a>),
    Func(Function<'a>),
}

#[derive(Debug, Clone)]
pub enum Call<'a> {
    Print(ArgList<'a>),
    Read(ArgList<'a>),
    Flush(ArgList<'a>),
    Alloc(ArgList<'a>),
    AllocA(ArgList<'a>),
    Func(&'a [u8], ArgList<'a>),
}

#[derive(Debug, Clone)]
pub enum ParamList<'a> {
    Params(Vec<Val<'a>>),
}

impl<'a> ParamList<'a> {
    pub fn into_params(self) -> Vec<Val<'a>> {
        match self {
            ParamList::Params(params) => params,
        }
    }
}

#[derive(Debug, Clone)]
pub enum ArgList<'a> {
    Args(Vec<Exp<'a>>),
}

impl<'a> ArgList<'a> {
    pub fn get_args(&self) -> &Vec<Exp<'a>> {
        match self {
            ArgList::Args(args) => args,
        }
    }
}
