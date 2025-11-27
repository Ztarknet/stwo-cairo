# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Stwo-Cairo is a proving system that enables proving Cairo programs with the Stwo prover, powered by Circle STARKs. The project consists of three main components:

1. **cairo-prove** - CLI tool for end users to prove and verify Cairo program executions
2. **stwo_cairo_prover** - Rust workspace containing the core prover implementation
3. **stwo_cairo_verifier** - Cairo workspace containing the on-chain verifier

## Build Commands

### Prover (Rust)
```bash
# Build cairo-prove CLI with optimizations
cd cairo-prove && ./build.sh

# Build prover workspace
cd stwo_cairo_prover && cargo build --release

# Run tests (may need increased stack size for some tests)
cd stwo_cairo_prover && cargo test

# Run slow tests
cd stwo_cairo_prover && cargo test --features slow-tests

# Format code
cd stwo_cairo_prover && ./scripts/rust_fmt.sh

# Lint
cd stwo_cairo_prover && ./scripts/clippy.sh
```

### Verifier (Cairo)
```bash
cd stwo_cairo_verifier

# Install dependencies (requires asdf)
asdf install

# Run tests
scarb test

# Build
scarb build
```

## Architecture

### Prover Crates (`stwo_cairo_prover/crates/`)

- **adapter** - Converts Cairo VM execution traces into prover inputs. Handles memory layout, builtin segments, opcode decoding, and state transitions. Key type: `ProverInput`.

- **cairo-air** - Defines the AIR (Algebraic Intermediate Representation) for Cairo. Contains component definitions for all opcodes, builtins (Pedersen, Poseidon, Bitwise, etc.), and range checks. Components are in `src/components/`.

- **prover** - Core proving logic. Generates witnesses and produces STARK proofs using the Stwo proving system.

- **common** - Shared types and preprocessed column definitions used by both prover and verifier.

- **cairo-serialize** / **cairo-serialize-derive** - Serialization for proof format compatible with Cairo verifier.

- **dev_utils** - Development binaries: `prove`, `verify`, `run_and_prove`, `convert_proof_format`, etc.

- **utils** - Utility functions and helpers.

### Verifier Crates (`stwo_cairo_verifier/crates/`)

- **cairo_verifier** - Main verifier entry point with `main` function that verifies proofs.

- **verifier_core** - Core verification logic: FRI, polynomial commitments, channel, circle domain operations.

- **cairo_air** - Cairo-side AIR definitions matching the Rust prover's AIR.

- **constraint_framework** - Framework for evaluating AIR constraints in Cairo.

- **verifier_utils** - Utility functions for the verifier.

### Key Binary

The main entry point for users is `cairo-prove`:
```bash
cairo-prove prove <executable.json> <output.json> --arguments <args>
cairo-prove verify <proof.json> [--with-pedersen]
```

## Important Configuration

- Rust toolchain: `nightly-2025-07-14` (see `stwo_cairo_prover/rust-toolchain.toml`)
- Scarb version: 2.12.2 (see `.tool-versions`)
- Cairo programs must have `enable-gas = false` in their `Scarb.toml`

## Testing Profiles

The prover has special Cargo profiles for development:
- `witness-opt-1` - Optimizes witness generation to avoid stack overflows in tests
- `adapter-release` - Optimized adapter builds for benchmarking

## Proof Formats

Proofs can be output in different formats:
- JSON (default)
- Cairo serde format (for verifier input via `--proof-format cairo-serde`)
