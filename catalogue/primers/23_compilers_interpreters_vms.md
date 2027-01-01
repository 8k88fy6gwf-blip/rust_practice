# Primer 23: Compilers, Interpreters & Virtual Machines — From Source to Semantics

> How a wall of text becomes a running program: lexing, parsing, name resolution, type checking, IR and SSA, bytecode VMs, closures, garbage collection, JIT compilation, and the frontier of verified and WebAssembly compilers — with Rust implementations at each stage.

---

## 0. Roadmap and how to use this primer

Compilers are the best single project for learning data structures, algorithms, systems, and language design at the same time. Read one stage, then write the smallest program that exercises it. Each stage builds on the previous one, so a working mini-language grows from 200 lines to a few thousand.

| Stage | Concept | What you build | You can explain… |
| :---: | :--- | :--- | :--- |
| 1 | Lexing | Token stream with spans | maximal munch, lookahead, string escapes |
| 2 | Parsing | AST via recursive descent + Pratt | precedence, associativity, error recovery |
| 3 | Binding & types | Symbol tables, type checker | scopes, shadowing, inference, diagnostics |
| 4 | IR & SSA | Three-address code, CFG, phi nodes | dominance, constant folding, DCE |
| 5 | Bytecode VM | Stack machine + disassembler | opcode encoding, call frames, dispatch |
| 6 | Closures & GC | Upvalues, mark-sweep collector | environments, roots, tracing vs refcount |
| 7 | Optimization | Folding, inlining, LICM | semantics preservation, pass ordering |
| 8 | JIT | Baseline + tracing/tiering | profiling, deoptimization, codegen |
| 9 | Frontier | Wasm, verified compilers, effects | Wasm validation, CompCert, borrow checking |

Companion reading in this repo: [Primer 16 — Low-Level Rust Systems](16_low_level_rust_systems.md), [Primer 06 — Systems, Memory & Concurrency](06_systems_memory_and_concurrency.md), and [Primer 17 — GPU Kernel Programming](17_gpu_kernel_programming.md) for how compilers lower to parallel hardware.

---

## 1. The compiler pipeline in one picture

```
source text
   │  lexer (chars → tokens)
   ▼
token stream ──► parser (tokens → tree)
   │
   ▼
AST ──► resolver (names → symbols) ──► type checker (types + diagnostics)
   │
   ▼
HIR / MIR ──► IR & SSA ──► optimization passes
   │
   ├──► interpreter (walk the AST / bytecode)
   ├──► bytecode VM (stack or register machine + GC)
   └──► native code (LLVM/Cranelift/JIT) or WebAssembly
```

Two axes classify implementations:

- **Execution strategy:** a *tree-walking interpreter* evaluates the AST directly (slow but tiny); a *bytecode VM* compiles to compact instructions and loops over them; an *AOT compiler* emits machine code before the program runs; a *JIT* emits machine code while the program runs, using runtime profiles.
- **Phase separation:** front end (syntax + semantics, language-specific), middle end (IR, optimization, target-independent), back end (register allocation, instruction selection, ABI, machine code). Rust's `rustc` follows this with HIR, MIR, and LLVM/Cranelift back ends.

The single most useful design rule: **keep each representation immutable and inspectable**. A `--dump-tokens`, `--dump-ast`, `--dump-ir` flag after each stage turns compiler debugging from guesswork into reading.

---

## 2. Lexing: from characters to tokens

A lexer turns a byte/character stream into tokens: identifiers, literals, keywords, operators, punctuation, and span metadata (`start..end` byte offsets plus line/column for diagnostics).

- **Maximal munch:** at each position consume the longest valid token (`<=` beats `<`, `>=` beats `>`, `1.5e-3` is one float). A common bug is matching `=` before `==`.
- **Whitespace and comments** are usually skipped but tracked for spans; nested block comments (`/* /* */ */`) need a depth counter.
- **String and numeric literals** need careful state machines: escapes (`\n`, `\x41`, `\u{1F600}`), raw strings, underscores in numbers (`1_000_000`), hex/binary/octal prefixes, and invalid-byte diagnostics.
- **Keywords vs identifiers:** lex as an identifier then map via a lookup table (or match on `&str`), so keywords can be contextual (e.g. `async`, `union`).
- **Spans everywhere:** every token carries its source range; the parser combines spans into AST nodes so later phases can point at exact source.

A compact hand-written lexer in Rust:

```rust
#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Ident(String),
    Int(i64),
    Plus, Minus, Star, Slash,
    LParen, RParen, Eq,
    KwLet,
    Eof,
}

#[derive(Debug, Clone, Copy)]
struct Span { start: usize, end: usize }

fn lex(src: &str) -> Result<Vec<(Tok, Span)>, String> {
    let bytes = src.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < bytes.len() {
        let start = i;
        let c = bytes[i] as char;
        if c.is_whitespace() { i += 1; continue; }
        if c.is_ascii_alphabetic() || c == '_' {
            while i < bytes.len() && ((bytes[i] as char).is_alphanumeric() || bytes[i] == b'_') { i += 1; }
            let word = &src[start..i];
            let tok = if word == "let" { Tok::KwLet } else { Tok::Ident(word.to_string()) };
            out.push((tok, Span { start, end: i }));
            continue;
        }
        if c.is_ascii_digit() {
            while i < bytes.len() && (bytes[i] as char).is_ascii_digit() { i += 1; }
            let n = src[start..i].parse().map_err(|_| "bad integer")?;
            out.push((Tok::Int(n), Span { start, end: i }));
            continue;
        }
        let tok = match bytes[i] {
            b'+' => Tok::Plus, b'-' => Tok::Minus, b'*' => Tok::Star, b'/' => Tok::Slash,
            b'(' => Tok::LParen, b')' => Tok::RParen, b'=' => Tok::Eq,
            other => return Err(format!("unexpected byte {other:#x} at {i}")),
        };
        i += 1;
        out.push((tok, Span { start, end: i }));
    }
    out.push((Tok::Eof, Span { start: bytes.len(), end: bytes.len() }));
    Ok(out)
}
```

Real lexers (rustc's `rustc_lexer`, `logos`, `lexgen`) are still hand-written or table-driven DFAs; regex libraries are usually too slow for compilers because error spans and maximal munch must be exact.

---

## 3. Parsing: from tokens to trees

The parser recognizes the grammar and produces an AST. For hand-written compilers, **recursive descent + Pratt parsing** is the pragmatic default:

- **Recursive descent** handles statements and declarations: one function per non-terminal (`parse_stmt`, `parse_block`, `parse_fn`). It is readable, debuggable, and supports great error messages.
- **Pratt parsing** (precedence climbing) handles expressions with a table of `(prefix, infix, precedence)` per token. It handles unary, binary, ternary, call, index, and member access uniformly and gives exact precedence/associativity.

```rust
// Grammar sketch
// expr   := equality
// equality := comparison ( ("==" | "!=") comparison )*
// comparison := term ( ("<" | ">") term )*
// term   := factor ( ("+" | "-") factor )*
// factor := unary ( ("*" | "/") unary )*
// unary  := ("-" | "!") unary | call
// call   := primary ( "(" args? ")" )*
// primary:= Int | Ident | "(" expr ")"
```

Key ideas:

- **Left-associative** binary operators loop (`while` over same precedence); **right-associative** operators (`=`, `**`) recurse. Precedence tables prevent subtle bugs like `1 - 2 - 3` parsing as `1 - (2 - 3)`.
- **LL(1) vs LR(1):** LL parsers read left-to-right and build a leftmost derivation; LR parsers (yacc/bison, `lalrpop`) are bottom-up and accept a wider class of grammars. Most modern languages use hand-written recursive descent because error recovery and incremental parsing matter more than grammar elegance.
- **Error recovery:** on an unexpected token, report a diagnostic and skip to a synchronizing token (`;`, `}`, next statement) so one syntax error does not produce a cascade of 50 false errors. Report *expectations*: "expected `)` or `,`, found `}`".
- **AST design:** spans on every node; use enums for expressions and statements. Keep the AST close to syntax; desugar only in a later lowering step so diagnostics stay faithful to the source.

```rust
enum Expr {
    Int(i64, Span),
    Ident(String, Span),
    Unary { op: UnOp, rhs: Box<Expr>, span: Span },
    Binary { op: BinOp, lhs: Box<Expr>, rhs: Box<Expr>, span: Span },
    Call { callee: Box<Expr>, args: Vec<Expr>, span: Span },
}
```

---

## 4. Semantics: scopes, symbols, and types

Syntax is only the beginning; semantics assign meaning.

- **Name resolution / binding:** walk scopes (lexical environments) and map each identifier use to a declaration. Handle shadowing (`let x = 1; let x = x + 1;` — the right-hand `x` refers to the outer binding), globals, imported names, and duplicate-definition errors. Many languages desugar to de Bruijn indices or slot indices during this pass.
- **Symbol tables:** a stack of scopes for locals, a module map for top-level items. Record each symbol's kind, type, visibility, mutability, and span.
- **Type checking:** assign types bottom-up, check compatibility, and infer where possible. For simple languages a bidirectional checker (expressions check against an expected type, otherwise synthesize a type) is enough; for ML-family languages, Hindley–Milner infers principal types with unification (algorithm W, union-find for type variables).
- **Static analyses:** lints, definite-assignment, reachability, exhaustiveness of `match`, move/borrow checking. Rust's borrow checker is a static region/ownership analysis: it tracks loans, lifetimes, and moves and rejects aliasing that could cause use-after-free or data races.
- **Diagnostics are a product feature:** good compilers emit primary messages plus labeled spans, notes with suggestions, and machine-applicable fixes. Decide the error data model early: `Diagnostic { level, message, primary_span, labels, notes }`.

A tiny typed environment:

```rust
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
enum Ty { Int, Bool, Fun(Vec<Ty>, Box<Ty>) }

struct Checker { scopes: Vec<HashMap<String, Ty>> }

impl Checker {
    fn lookup(&self, name: &str) -> Option<&Ty> {
        self.scopes.iter().rev().find_map(|s| s.get(name))
    }
    fn check_bin(&self, op: BinOp) -> Result<Ty, String> {
        match op {
            BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div => Ok(Ty::Int),
            BinOp::Lt | BinOp::Eq => Ok(Ty::Bool),
        }
    }
}
```

---

## 5. Intermediate representations and SSA

Once the AST is well-typed, lower it to an IR so optimizations do not depend on syntactic sugar.

- **Three-address code:** `t1 = a + b`, `if t1 < t2 goto L1`, `return t3`. Each instruction has at most one operator and explicit temporaries.
- **Control-flow graph (CFG):** basic blocks (straight-line instruction sequences) connected by `goto`/branch edges. Almost every optimization is a CFG analysis.
- **SSA form:** every variable is assigned exactly once, and joins insert `phi` nodes (`x3 = phi(x1 from B1, x2 from B2)`). SSA makes def-use chains explicit and turns dataflow analyses into graph reachability. Dominance frontiers tell you where to place phi nodes.
- **Typical passes:**
  - *Constant folding / propagation:* `x = 2 + 3` → `x = 5`.
  - *Dead code elimination:* remove instructions whose results are unused and that have no side effects.
  - *Common subexpression elimination:* reuse `a + b` computed earlier when operands are unchanged.
  - *Inlining & specialization:* substitute a small callee at call sites; monomorphize generic functions.
  - *Loop-invariant code motion (LICM):* hoist computations out of loops when operands do not change.
  - *Strength reduction:* replace `x * 2` with `x << 1` when profitable.
- **Correctness discipline:** each pass must preserve observable behavior (including panics and errors in Rust). A golden-file test suite (input IR → expected IR) catches regressions cheaply. Rust's MIR gives a real example: a mid-level, typed, basic-block CFG with explicit borrow/switch terminators, then LLVM IR gets the target-specific work.

---

## 6. Bytecode virtual machines

A bytecode VM compiles the AST to a flat instruction array, then executes it in a tight loop.

- **Stack machines (JVM, CPython, Wasm before registerization, Lua 4/5 hybrid):** instructions push/pop an operand stack. Encoding is simple and code density is good; dispatch overhead is higher.
  ```
  CONST 2; CONST 3; ADD; STORE x; LOAD x; PRINT
  ```
- **Register machines (Lua 5+, V8 Ignition is accumulator-based):** instructions name registers (`ADD r2, r0, r1`). Fewer instructions but more decode complexity and register allocation in the compiler.
- **Instruction encoding:** an enum in Rust is easy to prototype (`enum Op { Const(i64), Add, Load(u16), Store(u16), Jump(u32), Call(u16) }`); a production VM uses a dense byte array (1-byte opcode + operands, varint constants) to improve cache locality. `match` on the opcode becomes a computed jump in C/C++ JITs.
- **Call frames:** a frame holds the return instruction pointer, base pointer to the stack, locals, and module/closure reference. Keep the value stack and frame stack separate for clarity and better bounds-check elimination.
- **Dispatch loop:**

```rust
enum Op { Const(i64), Add, Sub, Mul, Div, Print, Halt }

fn run(code: &[Op]) -> Result<(), String> {
    let mut stack: Vec<i64> = Vec::new();
    let mut ip = 0;
    while ip < code.len() {
        match &code[ip] {
            Op::Const(n) => stack.push(*n),
            Op::Add => { let (b, a) = (pop(&mut stack)?, pop(&mut stack)?); stack.push(a + b); }
            Op::Sub => { let (b, a) = (pop(&mut stack)?, pop(&mut stack)?); stack.push(a - b); }
            Op::Mul => { let (b, a) = (pop(&mut stack)?, pop(&mut stack)?); stack.push(a * b); }
            Op::Div => { let (b, a) = (pop(&mut stack)?, pop(&mut stack)?); stack.push(a.checked_div(b).ok_or("div by zero")?); }
            Op::Print => println!("{}", pop(&mut stack)?),
            Op::Halt => break,
        }
        ip += 1;
    }
    Ok(())
}

fn pop(stack: &mut Vec<i64>) -> Result<i64, String> {
    stack.pop().ok_or_else(|| "stack underflow".to_string())
}
```

Production VMs add bounds-checked constants, deduplicated string pools, exception/unwind tables, GC safepoints, and a bytecode verifier (Wasm requires validation before execution) so malformed bytecode cannot corrupt the host.

---

## 7. Runtime: closures, objects, and garbage collection

Once functions are first-class, the runtime needs environments.

- **Closures:** a closure is a function code pointer plus captured variables. Locals that escape are *boxed* (heap-allocated cells or upvalues). In a VM, each closure stores upvalue descriptors; when the outer frame exits, open upvalues are closed by copying the value to the heap. Rust uses `Fn`/`FnMut`/`FnOnce` with capture analysis at compile time; dynamic languages box environments.
- **Object model:** class-based objects hold a vtable/class pointer + fields; prototypes can be hash maps or hidden classes (V8 shape transitions). For interpreters, an arena of `Rc<RefCell<Value>>` is acceptable; for a language with cycles, use tracing GC.
- **Mark-and-sweep:** mark from roots (stack, globals, frames, temporary roots) then sweep unmarked objects. Simple and handles cycles. **Generational GC** splits young/old objects because most die young, and **incremental/concurrent** collectors bound pause times.
- **Reference counting** frees immediately but cannot collect cycles without cycle detection; Rust's `Rc<T>` is the static counterpart with compile-time ownership instead of runtime tracing.
- **Rooting discipline is the classic bug source:** any object touched across an allocation must be reachable from roots; forgetting to root a temporary causes use-after-free. Safety valves: a shadow stack, handles instead of raw pointers, or a moving collector with precise stack maps.

---

## 8. JIT compilation and optimization

JITs compile hot code at runtime using profiles gathered while interpreting.

- **Baseline JIT:** translate bytecode to native code quickly with little optimization (V8 Sparkplug, JavaScriptCore Baseline).
- **Optimizing JIT:** recompile hot functions using type feedback (monomorphic inline caches, known shapes) and speculative optimizations (inlining, unboxing, loop unrolling), plus **deoptimization** back to interpreter state when a guard fails. V8 TurboFan and SpiderMonkey IonMonkey are examples.
- **Tracing JITs:** record a hot loop's executed path into a linear trace, optimize the trace, and add guards to side exits (LuaJIT, PyPy). Great for loops, awkward for branchy code.
- **Codegen back ends:** Cranelift (fast compile, good-enough code; used by Wasmtime and rustc's `-Z codegen-backend`), LLVM (heavyweight, best optimization), Dynasm/x86 encoders for tiny JITs.
- **Register allocation:** graph coloring or linear scan maps virtual registers to physical ones; spilling moves values to the stack. ABI calling conventions and prologues/epilogues must obey the platform.
- **WebAssembly:** a portable bytecode with structured control flow, formal validation semantics, linear memory sandboxing, and a defined JS API. It is a distribution target for C/C++/Rust, not a typical scripting language runtime; Wasm GC (2023+) adds managed structs/arrays and typed function references.

---

## 9. Frontier: language design, verification, and safety

- **Region/ownership checking** (Rust, Pony, Vale): static aliasing control replaces GC; writing one is a great way to internalize borrow checking. Start with a simple affine/linear type system and add loans/lifetimes.
- **Effect systems and capabilities:** track IO, exceptions, or allocation in types; algebraic effects model handlers modularly.
- **Verified compilers:** CompCert is a formally verified C compiler (Coq proof that the generated assembly behavior refines the C semantics). Translation validation (check each compilation run) and superoptimization (SMT-search for shortest instruction sequences) are active research.
- **Wasm tooling:** WAT/Wasm text format, `wasm-tools`, component model, WASI. Compiling a toy language to Wasm teaches validation, linear memory, and host imports.
- **Incremental & query-based compilation:** rustc's query system memoizes compiler phases for IDE use; Salsa and tree-sitter brought incremental parsing to editors.
- **Diagnostics and developer experience** are now a core compiler research area: error recovery, typo suggestions, and end-user programming (Hazel).

---

## 10. Build-your-own project ladder

1. **Calculator:** lexer + Pratt parser + evaluator over `f64`; support variables and assignment.
2. **Tree-walking interpreter:** `let`, functions, closures, booleans, `if`/`while`, `return`, recursion; spans in every error.
3. **Bytecode VM:** compile statements/expressions to a stack machine; disassembler; constant folding; local slots instead of string lookup.
4. **Functions & frames:** call/return, argument copying, stack traces, tail calls.
5. **Closures:** upvalue capture, closed upvalues, mutation through captures.
6. **GC:** mark-sweep collector with a shadow stack; stress mode that collects on every allocation.
7. **Static types:** resolver + simple type checker; then add generics/inference and exhaustiveness checking.
8. **Optimizer:** CFG, SSA construction, constant propagation, DCE, inlining; golden-file IR tests.
9. **JIT or Wasm backend:** compile a typed subset to WebAssembly or native code via Cranelift; add a fast baseline tier and an optimizing tier.
10. **Language feature:** modules, pattern matching, or an ownership/borrow checker for a mini Rust.

For each stage, write differential tests: compare the interpreter and compiled/optimized paths on random programs; they must agree.

---

## 11. Common pitfalls

- **Precedence bugs:** unary minus vs exponentiation (`-2^2`), assignment associativity, `a < b < c` chains. Test a precedence table explicitly.
- **Off-by-one spans:** byte offsets vs char indices vs UTF-8; Unicode identifiers/strings need char boundaries. Never slice a `str` at a non-boundary.
- **Infinite recursion / stack overflow** on deeply nested input; depth-limit the parser and catch recursion in the evaluator.
- **Error cascades:** one bad token producing hundreds of diagnostics; recover at statement boundaries.
- **GC root bugs:** holding a raw pointer to an object across allocation. Use a handle table or ensure every temporary is rooted.
- **Semantic drift between interpreter and optimizer:** add fuzz/differential tests; keep a `--no-opt` flag.
- **Integer overflow semantics:** decide early whether arithmetic wraps, traps, or promotes; Rust debug/release behavior differs (`wrapping_*`/`checked_*` make it explicit).
- **Resource limits:** unbounded recursion, memory, or loop counts turn into DoS in sandboxed runtimes; add fuel/step limits and memory caps.

---

## 12. Glossary and further reading

- **AOT:** ahead-of-time compilation.
- **AST:** abstract syntax tree.
- **Basic block:** straight-line instruction sequence with one entry and one exit.
- **CFG:** control-flow graph.
- **CPS:** continuation-passing style, an IR where control flow is explicit function calls.
- **Deopt:** fall back from optimized code to interpreter state when a guard fails.
- **HIR/MIR:** Rust's high-level and mid-level IRs.
- **Inline cache:** a call-site cache for method/type lookups in dynamic languages.
- **IR:** intermediate representation.
- **JIT:** just-in-time compilation.
- **Pratt parser:** precedence-climbing expression parser.
- **SSA:** static single assignment.
- **Span:** source range attached to tokens and AST nodes.
- **VM:** virtual machine executing bytecode.

Classic books and courses: *Crafting Interpreters* (Nystrom, free online), *Writing an Interpreter in Go* / *Writing a Compiler in Go* (Ball), *Engineering a Compiler* (Cooper & Torczon), *Compilers: Principles, Techniques, and Tools* (Aho et al., "the Dragon Book"), *Modern Compiler Implementation* (Appel), *Types and Programming Languages* (Pierce), and the LLVM, Cranelift, WebAssembly, and rustc-dev-guide documentation. The curated [Reference Library](../../RUST_REFERENCES.md) lists the direct links.
