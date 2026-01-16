# Authpiler

Authpiler is an experimental multi-language compiler driver. It focuses on a clear, modular
pipeline that can eventually host real frontends and backends for languages like JavaScript
and Python.

## What it does today

- Parses source into a lightweight AST model.
- Lowers into a small IR structure.
- Applies placeholder optimization passes.
- Emits either IR metadata or a tiny binary artifact.

## Usage

```bash
ucc <input> --lang <language> --target <target> [options]
```

Example:

```bash
ucc examples/hello.py --lang python --target native -O2
```

Supported language identifiers: `c`, `cpp`, `rust`, `go`, `python`, `js`, `lua`.

Targets: `native`, `wasm`, `llvm`, `jvm`, `dotnet`.
