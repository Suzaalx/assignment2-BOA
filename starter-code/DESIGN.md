# Boa Compiler – Design Notes

## Overview
This compiler implements the Boa language (variables + binary operators) by compiling to x86-64 assembly. The result is left in `rax` and the runtime prints it.

## Design Decisions

### AST and parsing
- **AST**: Matches the spec: `Expr` has `Num`, `Var`, `Let`, `UnOp`, `BinOp`; unary/binary ops are separate enums.
- **Parsing**: Uses the `sexp` crate. Atoms are matched as `Atom::I` (integers), `Atom::S` (identifiers); lists are matched by shape (e.g. `let` has list of bindings + body; binary ops have two operands). Keywords `let`, `add1`, `sub1`, `negate` are rejected as variable names.

### Environment and stack
- **Environment**: `HashMap<String, i32>` mapping variable names to stack offsets (positive: variable at `[rsp - offset]`).
- **Stack layout**: First variable at offset 8, then 16, 24, … (each slot 8 bytes). Uses the x86-64 red zone (up to 128 bytes below `rsp`) so no `sub rsp` is emitted for small programs.
- **Let**: Bindings are compiled left-to-right; each result is stored at the next offset and the name is added to the env before compiling the next binding and the body. Inner scopes extend the env (clone + insert), so shadowing is correct.

### Code generation
- **Numbers**: `mov rax, imm`
- **Variables**: `mov rax, [rsp - offset]` from env
- **Let**: For each `(name, expr)` compile `expr`, then `mov [rsp - offset], rax`, insert name in env, bump offset by 8; then compile body with the new env.
- **Unary ops**: Compile operand (result in `rax`), then `add rax, 1` / `sub rax, 1` / `imul rax, -1`.
- **Binary ops**: Compile left, save in `[rsp - stack_offset]`, compile right (result in `rax`), then:
  - `+`: `add rax, [rsp - stack_offset]`
  - `-`: left minus right via `mov rbx, [rsp - stack_offset]`, `sub rbx, rax`, `mov rax, rbx`
  - `*`: `imul rax, [rsp - stack_offset]`
  Binary ops use `stack_offset` and `stack_offset+8` for the two temporaries so they do not clash with let bindings.

### Error handling
- **Unbound variable**: Lookup fails in env → panic with message.
- **Duplicate binding**: In a single `let`, if the same name appears more than once → panic.
- **Keyword as identifier**: If an identifier is `let`/`add1`/`sub1`/`negate` → panic.
- **Invalid shape**: Wrong list length or structure → panic.

## Running on Apple Silicon (ARM64)
The compiler emits **x86-64** assembly. On an ARM64 Mac, the default `rustc` is arm64, so linking the nasm-built object (x86_64) fails. To run the `.run` executables you need an x86_64 environment, for example:

- Install the x86_64 Rust target and use it when linking:
  `rustup target add x86_64-apple-darwin`
  Then build/link the runtime with that target (e.g. build the runtime with `cargo build --target x86_64-apple-darwin` and link with the x86_64 toolchain), or
- Use an x86_64 terminal (e.g. under Rosetta) and an x86_64 Rust toolchain so that `make test` builds and runs x86_64 binaries.

The compiler itself (`cargo run`) and all `.snek` → `.s` compilation work on any platform; only the assemble+link+run step requires x86_64.
