//! Project 23: Bytecode Virtual Machine & Garbage Collector
//!
//! Implement a stack-based bytecode VM paired with a mark-and-sweep GC
//! over an arena of heap pairs capable of collecting cyclic object graphs.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Handle(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Value {
    Null,
    Int(i64),
    Bool(bool),
    Obj(Handle),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pair {
    pub car: Value,
    pub cdr: Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    PushInt(i64),
    PushBool(bool),
    Add,
    Sub,
    Mul,
    Eq,
    LoadLocal(usize),
    StoreLocal(usize),
    AllocPair,
    GetCar,
    GetCdr,
    SetCar,
    SetCdr,
    Jump(usize),
    JumpIfFalse(usize),
    Halt,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VmError {
    StackUnderflow,
    TypeMismatch,
    InvalidHandle(Handle),
}

#[derive(Debug, Default)]
pub struct Vm {
    stack: Vec<Value>,
    locals: Vec<Value>,
    heap: Vec<Option<Pair>>,
    marks: Vec<bool>,
}

impl Vm {
    pub fn new() -> Self {
        todo!()
    }

    pub fn alloc_pair(&mut self, car: Value, cdr: Value) -> Handle {
        todo!()
    }

    pub fn get_pair(&self, handle: Handle) -> Result<Pair, VmError> {
        todo!()
    }

    pub fn set_local(&mut self, slot: usize, val: Value) {
        todo!()
    }

    pub fn push_root(&mut self, val: Value) {
        todo!()
    }

    pub fn pop_root(&mut self) -> Option<Value> {
        todo!()
    }

    /// Run a mark-and-sweep pass starting from `stack` and `locals`.
    /// Returns the number of objects freed.
    pub fn gc_collect(&mut self) -> usize {
        todo!()
    }

    pub fn live_objects(&self) -> usize {
        todo!()
    }

    pub fn exec(&mut self, code: &[Op]) -> Result<Value, VmError> {
        todo!()
    }
}
