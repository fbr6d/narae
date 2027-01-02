use crate::parser::expression::*;

#[derive(Debug, PartialEq)]
pub struct Statement(pub BodyType);

#[derive(Debug, PartialEq)]
pub enum StatementState {
    StatementHead,
    ExpectBody,
    ExpectEnd,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Label {
    pub id: usize,
    pub label: String,
}

#[derive(Debug, PartialEq, Clone)]
pub enum BodyType {
    Non,
    Ins(Instruction),
    InsPrefix(Instruction),
    Dir(Directive),
    Ass(Assignment),
}

#[derive(Debug, PartialEq, Clone)]
pub enum Instruction {
    Mov(TransferOperands),
    MovB(TransferOperands),
    MovW(TransferOperands),
    MovL(TransferOperands),
    MovQ(TransferOperands),

    Add(TransferOperands),
    AddB(TransferOperands),
    AddW(TransferOperands),
    AddL(TransferOperands),
    AddQ(TransferOperands),

    Sub(TransferOperands),
    SubB(TransferOperands),
    SubW(TransferOperands),
    SubL(TransferOperands),
    SubQ(TransferOperands),

    And(TransferOperands),
    AndB(TransferOperands),
    AndW(TransferOperands),
    AndL(TransferOperands),
    AndQ(TransferOperands),

    Or(TransferOperands),
    OrB(TransferOperands),
    OrW(TransferOperands),
    OrL(TransferOperands),
    OrQ(TransferOperands),

    Xor(TransferOperands),
    XorB(TransferOperands),
    XorW(TransferOperands),
    XorL(TransferOperands),
    XorQ(TransferOperands),

    Cmp(TransferOperands),
    CmpB(TransferOperands),
    CmpW(TransferOperands),
    CmpL(TransferOperands),
    CmpQ(TransferOperands),

    Test(TransferOperands),
    TestB(TransferOperands),
    TestW(TransferOperands),
    TestL(TransferOperands),
    TestQ(TransferOperands),

    Nop,
}

#[derive(Debug, PartialEq, Clone)]
pub struct TransferOperands(pub (Operand, Operand));

#[derive(Debug, PartialEq, Clone)]
pub enum Operand {
    Reg(RegisterType),
    Imm(Box<Expression>),
    Mem(MemoryType),
}

#[derive(Debug, PartialEq, Clone)]
pub enum MemoryType {
    AddressTuple(Option<Box<Expression>>, AddressTuple),
    RipRelative(Box<Expression>),
    InstructionValue(Box<Expression>),
}

#[derive(Debug, PartialEq, Clone)]
pub struct AddressTuple(
    pub Option<RegisterType>,
    pub Option<RegisterType>,
    pub Option<u8>,
);

#[derive(Debug, PartialEq, Clone)]
pub enum RegisterType {
    Low(LowReg),
    Word(WordReg),
    DWord(DWordReg),
    QWord(QWordReg),
    Ext(ExtReg),
}

#[derive(Debug, PartialEq, Clone)]
pub enum LowReg {
    Al,
    Cl,
    Dl,
    Bl,
    Spl,
    Bpl,
    Sil,
    Dil,
    Ah,
    Ch,
    Dh,
    Bh,
}

#[derive(Debug, PartialEq, Clone)]
pub enum WordReg {
    Ax,
    Cx,
    Dx,
    Bx,
    Sp,
    Bp,
    Si,
    Di,
}

#[derive(Debug, PartialEq, Clone)]
pub enum DWordReg {
    Eax,
    Ecx,
    Edx,
    Ebx,
    Esp,
    Ebp,
    Esi,
    Edi,
}

#[derive(Debug, PartialEq, Clone)]
pub enum QWordReg {
    Rax,
    Rcx,
    Rdx,
    Rbx,
    Rsp,
    Rbp,
    Rsi,
    Rdi,
}

#[derive(Debug, PartialEq, Clone)]
pub struct ExtReg {
    pub number: u8,
    pub suffix: ExtSuffix,
}

#[derive(Debug, PartialEq, Clone)]
pub enum ExtSuffix {
    None,
    B,
    W,
    D,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Directive {}

#[derive(Debug, PartialEq, Clone)]
pub struct Assignment {}
