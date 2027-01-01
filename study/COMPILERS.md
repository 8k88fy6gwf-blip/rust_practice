# Compilers, Interpreters & VMs — Active Recall Q&A Bank

Lexing, parsing, semantics, IR/SSA, bytecode VMs, closures, GC, JIT, and verification. Use with primer 23.

<details><summary>List the phases of a compiler pipeline and what each produces or checks.</summary>
Front end: lexer turns characters into tokens with spans; parser turns tokens into an AST; name resolution maps identifiers to declarations/symbols; type checking validates and infers types and reports diagnostics. Middle end: lowering to an IR (three-address code), CFG construction, SSA conversion, and optimization passes. Back end: target-specific lowering, instruction selection, register allocation, and machine-code emission (or bytecode/Wasm). Interpreters skip the back end and evaluate the AST or bytecode directly.
</details>

<details><summary>What is maximal munch in lexing, and why do tokens carry spans?</summary>
Maximal munch means consuming the longest possible valid token at each position (<= beats <, 1.5e-3 is one token). Implementations order checks or use a DFA so longer tokens win. Spans record byte offsets and line/column ranges for every token and AST node, enabling precise diagnostics, highlights, autofixes, and IDE features like go-to-definition.
</details>

<details><summary>Compare recursive-descent parsing with Pratt (precedence-climbing) parsing.</summary>
Recursive descent writes one function per grammar non-terminal (statements, blocks, declarations); it is readable, debuggable, and supports custom error recovery. Pratt parsing handles expressions using a per-token table of prefix/infix rules and binding powers, making precedence and associativity explicit while handling unary, binary, call, index, and member operators uniformly. Most modern hand-written compilers combine recursive descent for statements with Pratt for expressions; parser generators (LALRPOP, yacc) use LR/LL tables instead.
</details>

<details><summary>How are left-associative and right-associative binary operators parsed differently?</summary>
Left-associative operators loop at the same precedence: parse a left operand, then while the next token is an operator of that precedence, consume it and parse another operand at exactly that precedence level, building left-nested trees. Right-associative operators recurse at the same precedence instead of one higher, so `a = b = c` becomes `a = (b = c)` and `2 ** 3 ** 2` becomes `2 ** (3 ** 2)`.
</details>

<details><summary>What does name resolution do with scopes and shadowing?</summary>
The resolver walks lexical environments (a stack of scopes) and binds every identifier use to a declaration. With `let x = 1; let x = x + 1;`, the initializer's `x` resolves to the outer binding and the new declaration shadows it afterwards. It reports undefined names, duplicate definitions, and invalid uses; many implementations lower names to slot indices or de Bruijn indices for fast runtime lookup.
</details>

<details><summary>Contrast bidirectional type checking with Hindley–Milner type inference.</summary>
Bidirectional checking splits into synthesis (infer a type from an expression) and checking (verify an expression against an expected type); it is simple, gives good error locations, and suits languages with annotations and overloads. Hindley–Milner infers principal types for languages with let-polymorphism by generating type variables, unifying constraints (union-find), and generalizing at let bindings; it needs no annotations but errors can be harder to localize.
</details>

<details><summary>How is Rust's borrow checker an example of static analysis?</summary>
It tracks ownership, moves, and loans (lifetime regions and mutability) across control flow and rejects programs where a reference would outlive its referent or where aliasing and mutation conflict. It is a compile-time dataflow/region analysis, not runtime enforcement, relying on explicit lifetimes and non-lexical lifetimes to make accepted programs expressive. Miri can additionally interpret Rust to catch undefined behavior that the type system cannot.
</details>

<details><summary>What is SSA form and what role do phi nodes and dominance play?</summary>
In static single assignment, each variable is assigned exactly once, so every use refers to a unique definition. At control-flow joins, phi nodes select between definitions from incoming edges (`x3 = phi(x1 from B1, x2 from B2)`). Dominance (a block A dominates B if every path from entry to B goes through A) determines where phi nodes are needed via dominance frontiers, and makes def-use chains explicit for optimization. LLVM IR is in SSA form; Rust's MIR is a CFG-based IR with separate locals/borrows rather than SSA.
</details>

<details><summary>Name four common optimization passes and what each does.</summary>
Constant folding/propagation replaces operations on constants with their results (`2+3` → `5`). Dead code elimination removes instructions whose results are unused and that have no side effects. Common subexpression elimination reuses a previously computed expression with unchanged operands. Inlining substitutes a callee's body at a call site to enable further optimizations. Others: LICM hoists loop-invariant computations, strength reduction replaces multiplication by a power of two with shifts, and copy propagation removes redundant moves.
</details>

<details><summary>What is a control-flow graph (CFG) and why do optimizations work on it?</summary>
A CFG is a directed graph of basic blocks (straight-line instruction sequences with one entry and one exit) connected by jump/branch edges. It encodes all possible execution paths compactly, so analyses like liveness, dominance, reaching definitions, and constant propagation can propagate facts along edges to a fixed point. Most production IRs and optimizers (LLVM, MIR, Wasm bytecode) are built around CFGs.
</details>

<details><summary>Compare stack-based and register-based virtual machines.</summary>
Stack machines execute instructions that push/pop an operand stack (JVM, CPython, WebAssembly's validation model), giving compact encoding and simple compilers but more dispatch and stack traffic. Register machines name registers in instructions (Lua 5+, V8 Ignition is an accumulator machine), reducing instruction count but requiring register allocation and more complex encoding. Production VMs optimize dispatch with bytecode arrays, computed goto/JITs, and inline caches.
</details>

<details><summary>What does a bytecode VM dispatch loop do, and why do production VMs validate bytecode?</summary>
The loop fetches the opcode at the instruction pointer, decodes operands, executes the operation on a value stack or registers, and advances the IP, with separate frames for calls. Production VMs validate bytecode before execution (WebAssembly requires validation) to guarantee stack discipline, type safety, valid jumps, and memory bounds so malformed bytecode cannot corrupt the host or bypass sandboxing. Constants are pooled and call frames carry return addresses and locals.
</details>

<details><summary>How are closures implemented in an interpreter or VM?</summary>
A closure pairs a code pointer with captured variables. Variables that escape their defining function are boxed (heap-allocated cells); in stack-VM implementations the function's closure holds upvalue descriptors pointing to outer locals while alive. When the outer frame returns, open upvalues are closed by copying their values into heap cells. Rust statically decides captures and implements closures via `Fn`/`FnMut`/`FnOnce` traits with compiler-generated structs instead of runtime environments.
</details>

<details><summary>Explain the mark-and-sweep garbage collection algorithm and the role of roots.</summary>
Roots (stack slots, globals, registers, frames, temporary handles) seed a graph traversal that marks every reachable object. The sweep phase scans the heap and frees unmarked objects, optionally coalescing free blocks or moving survivors. Mark-and-sweep handles cycles, unlike naive reference counting. Every object referenced across an allocation must stay reachable from a root or the collector may free it mid-use; shadow stacks and precise stack maps solve this.
</details>

<details><summary>Compare reference counting with tracing GC, including cycles and pause behavior.</summary>
Reference counting frees an object immediately when its count drops to zero, gives predictable latency, but cannot reclaim reference cycles without cycle detection and adds overhead to every pointer copy. Tracing GC (mark-sweep, copying, generational, incremental/concurrent) reclaims cycles and batches work, but causes pauses and needs precise root information; generational collectors exploit the fact that most objects die young. Rust's `Rc`/`Arc` is compile-time-checked reference counting with `Weak` to break cycles, while `Box`/ownership replaces GC in safe Rust.
</details>

<details><summary>Distinguish baseline JIT, optimizing JIT, and tracing JIT, and explain deoptimization.</summary>
A baseline JIT quickly translates bytecode into unoptimized machine code. An optimizing JIT recompiles hot functions using runtime type profiles (monomorphic inline caches, inlining, unboxing) and adds guards; when a guard fails, deoptimization reconstructs interpreter state and continues in the baseline/interpreter. A tracing JIT records the hot path through loops and compiles that linear trace with guards for side exits (LuaJIT, PyPy). Cranelift is a fast general-purpose backend; LLVM is heavier and more optimizing.
</details>

<details><summary>What does register allocation do, and what causes spills?</summary>
Register allocation maps virtual registers (unlimited in the IR) to a limited set of physical CPU registers while respecting calling conventions and instruction constraints. Graph coloring or linear scan builds interference graphs from liveness; when demand exceeds available registers, values are spilled to stack slots with loads/stores, increasing instruction count and memory traffic. Live range splitting and coalescing improve results.
</details>

<details><summary>Why does WebAssembly validate modules, and how does its execution model work?</summary>
Wasm is a portable bytecode with structured control flow, explicit types, and linear memory. Before execution the engine validates the module (type checking, stack discipline, branch targets, memory operations) so the code cannot escape the sandbox or corrupt engine state; compilation can then assume invariants. Linear memory is bounds-checked/sandboxed, and imports/exports define the JS/embedding API. Wasm GC adds managed structs/arrays and typed function references; Wasmtime/Cranelift is a popular JIT runtime.
</details>

<details><summary>What are HIR and MIR in rustc, and why does rustc use multiple IRs?</summary>
HIR (high-level IR) is a desugared, resolved representation close to Rust source, used for type checking, name resolution results, and lints. THIR (typed HIR) feeds MIR (mid-level IR): a CFG-based, typed, basic-block IR with explicit borrows, places, and terminators. MIR makes borrow checking, const evaluation, and optimizations (e.g. MIR inlining) tractable before lowering to LLVM IR or Cranelift. Multiple IRs let each stage pick the abstraction that makes its analysis simplest.
</details>

<details><summary>What is a verified compiler, and what are translation validation and superoptimization?</summary>
A verified compiler comes with a machine-checked proof that its output preserves the source semantics under stated assumptions — CompCert is the canonical C compiler verified in Coq. Translation validation checks each individual compilation run with a verifier instead of proving the compiler once. Superoptimization uses search/SMT to find the shortest or fastest instruction sequence satisfying a semantics specification. Rust projects explore verified/safe backends and formal verification of compiler passes.
</details>
