//! Project 23: Bytecode Virtual Machine & Garbage Collector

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
        Self::default()
    }

    pub fn alloc_pair(&mut self, car: Value, cdr: Value) -> Handle {
        if let Some(idx) = self.heap.iter().position(Option::is_none) {
            self.heap[idx] = Some(Pair { car, cdr });
            self.marks[idx] = false;
            Handle(idx)
        } else {
            let idx = self.heap.len();
            self.heap.push(Some(Pair { car, cdr }));
            self.marks.push(false);
            Handle(idx)
        }
    }

    pub fn get_pair(&self, handle: Handle) -> Result<Pair, VmError> {
        self.heap
            .get(handle.0)
            .and_then(|o| *o)
            .ok_or(VmError::InvalidHandle(handle))
    }

    pub fn set_local(&mut self, slot: usize, val: Value) {
        if slot >= self.locals.len() {
            self.locals.resize(slot + 1, Value::Null);
        }
        self.locals[slot] = val;
    }

    pub fn push_root(&mut self, val: Value) {
        self.stack.push(val);
    }

    pub fn pop_root(&mut self) -> Option<Value> {
        self.stack.pop()
    }

    pub fn gc_collect(&mut self) -> usize {
        self.marks.fill(false);
        let mut worklist = Vec::new();
        for &v in self.stack.iter().chain(self.locals.iter()) {
            if let Value::Obj(h) = v {
                worklist.push(h);
            }
        }
        while let Some(h) = worklist.pop() {
            if let Some(marked) = self.marks.get_mut(h.0) {
                if !*marked {
                    *marked = true;
                    if let Some(pair) = self.heap[h.0] {
                        if let Value::Obj(c) = pair.car {
                            worklist.push(c);
                        }
                        if let Value::Obj(d) = pair.cdr {
                            worklist.push(d);
                        }
                    }
                }
            }
        }
        let mut freed = 0;
        for (slot, marked) in self.heap.iter_mut().zip(self.marks.iter_mut()) {
            if slot.is_some() && !*marked {
                *slot = None;
                freed += 1;
            }
            *marked = false;
        }
        freed
    }

    pub fn live_objects(&self) -> usize {
        self.heap.iter().filter(|o| o.is_some()).count()
    }

    fn pop(&mut self) -> Result<Value, VmError> {
        self.stack.pop().ok_or(VmError::StackUnderflow)
    }

    fn pop_int(&mut self) -> Result<i64, VmError> {
        match self.pop()? {
            Value::Int(n) => Ok(n),
            _ => Err(VmError::TypeMismatch),
        }
    }

    fn pop_handle(&mut self) -> Result<Handle, VmError> {
        match self.pop()? {
            Value::Obj(h) => Ok(h),
            _ => Err(VmError::TypeMismatch),
        }
    }

    pub fn exec(&mut self, code: &[Op]) -> Result<Value, VmError> {
        let mut ip = 0;
        while ip < code.len() {
            let op = code[ip];
            ip += 1;
            match op {
                Op::PushInt(n) => self.stack.push(Value::Int(n)),
                Op::PushBool(b) => self.stack.push(Value::Bool(b)),
                Op::Add => {
                    let b = self.pop_int()?;
                    let a = self.pop_int()?;
                    self.stack.push(Value::Int(a.wrapping_add(b)));
                }
                Op::Sub => {
                    let b = self.pop_int()?;
                    let a = self.pop_int()?;
                    self.stack.push(Value::Int(a.wrapping_sub(b)));
                }
                Op::Mul => {
                    let b = self.pop_int()?;
                    let a = self.pop_int()?;
                    self.stack.push(Value::Int(a.wrapping_mul(b)));
                }
                Op::Eq => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    self.stack.push(Value::Bool(a == b));
                }
                Op::LoadLocal(slot) => {
                    let val = self.locals.get(slot).copied().unwrap_or(Value::Null);
                    self.stack.push(val);
                }
                Op::StoreLocal(slot) => {
                    let val = self.pop()?;
                    self.set_local(slot, val);
                }
                Op::AllocPair => {
                    let cdr = self.pop()?;
                    let car = self.pop()?;
                    let h = self.alloc_pair(car, cdr);
                    self.stack.push(Value::Obj(h));
                }
                Op::GetCar => {
                    let h = self.pop_handle()?;
                    self.stack.push(self.get_pair(h)?.car);
                }
                Op::GetCdr => {
                    let h = self.pop_handle()?;
                    self.stack.push(self.get_pair(h)?.cdr);
                }
                Op::SetCar => {
                    let val = self.pop()?;
                    let h = self.pop_handle()?;
                    let pair = self
                        .heap
                        .get_mut(h.0)
                        .and_then(Option::as_mut)
                        .ok_or(VmError::InvalidHandle(h))?;
                    pair.car = val;
                }
                Op::SetCdr => {
                    let val = self.pop()?;
                    let h = self.pop_handle()?;
                    let pair = self
                        .heap
                        .get_mut(h.0)
                        .and_then(Option::as_mut)
                        .ok_or(VmError::InvalidHandle(h))?;
                    pair.cdr = val;
                }
                Op::Jump(target) => ip = target,
                Op::JumpIfFalse(target) => match self.pop()? {
                    Value::Bool(false) => ip = target,
                    Value::Bool(true) => {}
                    _ => return Err(VmError::TypeMismatch),
                },
                Op::Halt => break,
            }
        }
        Ok(self.stack.last().copied().unwrap_or(Value::Null))
    }
}
