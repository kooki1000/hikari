# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

Hikari (光) is a statically-typed, stack-based bytecode language implemented in Rust. Its syntax uses Japanese keywords and full-width (ZenKaku) characters exclusively — there are no ASCII symbols in valid Hikari source (`.hkr` files), aside from the `#!` shebang line and ASCII inside string literals. See `README.md` for the full language reference (syntax, types, stdlib) if you need to read or write Hikari source.

## Commands

```sh
cargo build
cargo run -- examples/if.hkr        # run a .hkr file
cargo run                           # no file argument — starts the REPL
cargo test                          # run the whole suite (~638 tests)
cargo test <substring>              # run tests whose path/name matches (standard cargo filtering)
cargo fmt                           # before committing
cargo check
```

The `hikari` binary itself (once built) also has:
- `hikari 整形 [-i] <file.hkr>` — format Hikari source (`-i` = in place)
- `hikari 試験 <file.hkr>` — run all `試験_`-prefixed test functions in a Hikari program, using `確認` for assertions
- `hikari -c "<code>"`, `hikari -`, shebang-executable scripts — see README's CLI section

Do not confuse `hikari 試験` (Hikari's own test runner, for testing *Hikari programs*) with `cargo test` (the Rust test suite for the *implementation itself*).

## Architecture

**Read `docs/ARCHITECTURE.md` before making non-trivial changes to the compiler or VM** — it is detailed, kept in sync with the source, and answers most "how does X work" questions with file/line references. Highlights:

- Pipeline: `src/lexer.rs` → `src/parser/` → `src/modules.rs` (import resolution) → `src/lints.rs` (non-fatal, runs pre-import) → `src/typechecker/` → `src/compiler/` (codegen) → `src/vm/` → `src/diagnostic.rs` (Japanese error rendering). Wired together by `run_source`/`eval_repl_line` in `src/main.rs`.
- **Key invariant: the type checker does not rewrite the AST.** It only accepts or rejects; the compiler re-walks the same AST and assumes well-typedness, using `expect`/`panic!` at points the checker has already proven safe. A checker gap becomes a compiler panic — keep this contract in mind when touching either stage. The one exception is a small side channel (not an AST rewrite) passed from checker to compiler for lowering empty float-sum literals.
- Arrays, records, and maps have **reference semantics** (`Rc<RefCell<…>>` in `Value`); enums are by-value. Lambdas capture enclosing variables **by value** at creation time (so capturing a primitive snapshots it, but capturing an array/record/map captures the shared reference).
- Generics are **checker-only** — the unifier in `src/typechecker/generics.rs` resolves types at the call site, but the VM is type-erased, so one shared bytecode chunk serves every instantiation (no monomorphization).
- Bytecode fields are fixed-width (`u16` indices, `u8` counts); exceeding a limit is a compile error ("プログラムが大きすぎます"), not a silent wraparound.
- `src/fuzz_tests.rs` is a seeded, dependency-free fuzz harness (~25k inputs) driving lexer → parser → checker → compiler, asserting no panics — relevant when touching any of those stages.

## Other docs

- `docs/ROADMAP.md` — phase-by-phase feature history and status; check here before assuming a capability is missing.
- `docs/KNOWN_ISSUES.md` — open bugs/limitations found in past reviews, with root cause and file references. Check before re-reporting or re-fixing something already tracked here.
