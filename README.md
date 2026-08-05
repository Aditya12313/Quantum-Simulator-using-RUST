# Quantum Circuit Simulator in Rust

A modular and high-performance quantum circuit simulator written entirely in **Rust**. The simulator supports both **Statevector** and **Density Matrix** representations, featuring an extensible backend architecture, efficient bit-manipulation based gate implementations, circuit abstraction through an Intermediate Representation (HIR), measurement, and subsystem reduction via partial trace.

The project is designed with a focus on **performance, extensibility, and clean simulator architecture**, making it suitable for quantum algorithm development, simulator research, and future integration of noisy quantum computation.

---

# Features

## Statevector Simulation

- Efficient statevector representation
- Pure state initialization
- Arbitrary basis state initialization
- Quantum circuit execution
- Optimized bitwise gate application
- Full state measurement

---

## Density Matrix Simulation

- Pure state → Density matrix conversion
- Density matrix evolution
- Partial trace
- Reduced density matrices
- Generic backend support
- Foundation for future noisy simulation

---

## Circuit Infrastructure

- High-Level Intermediate Representation (HIR)
- Generic backend architecture
- Gate dispatcher
- Circuit execution engine
- Pass manager
- Backend-independent execution pipeline

---

# Implemented Quantum Gates

## Single-Qubit Gates

- Identity (I)
- Hadamard (H)
- Pauli-X
- Pauli-Y
- Pauli-Z

---

## Rotation Gates

- RX
- RY
- RZ

---

## Controlled Gates

- Controlled-X (CNOT)
- Controlled-Z
- Controlled-SWAP (Fredkin Gate)

---

# Density Matrix Operations

- Pure state construction

\[
\rho = |\psi\rangle\langle\psi|
\]

- Density matrix evolution

\[
\rho' = U\rho U^\dagger
\]

- Partial trace

\[
\rho_A=\mathrm{Tr}_B(\rho)
\]

---

# Simulator Architecture

```
                 User Input
                      │
                      ▼
              Circuit Construction
                      │
                      ▼
             High-Level IR (HIR)
                      │
                      ▼
                Pass Manager
                      │
                      ▼
             Generic Backend<T>
                      │
        ┌─────────────┴─────────────┐
        │                           │
        ▼                           ▼
  StateVector                DensityMatrix
        │                           │
        └─────────────┬─────────────┘
                      │
                      ▼
                 Gate Execution
```

---

# Backend Design

The simulator uses a generic backend architecture.

```rust
Backend<T>
```

where `T` implements a common quantum state interface.

Supported state representations:

- StateVector
- DensityMatrix

This allows the same execution engine to operate on different quantum state representations without modifying the circuit execution logic.

---

# Project Structure

```
src/
│
├── backend/
│   ├── backend.rs
│   ├── quantum_backend.rs
│   └── quantum_state.rs
│
├── circuit/
│
├── execution/
│
├── ir/
│
├── pass_manager/
│
├── state_vector/
│
├── density_matrix/
│
├── gates/
│   ├── h/
│   ├── x/
│   ├── y/
│   ├── z/
│   ├── rx/
│   ├── ry/
│   ├── rz/
│   ├── cnot/
│   ├── cz/
│   └── cswap/
│
├── measurement/
│
└── representation/
```

---

# Mathematical Formalism

## Statevector

The simulator represents an n-qubit pure quantum state as

\[
|\psi\rangle=
\sum_{i=0}^{2^n-1}
\alpha_i|i\rangle
\]

where

- amplitudes are stored in a contiguous vector
- little-endian qubit ordering is used

---

## Density Matrix

Mixed and reduced states are represented as

\[
\rho=
|\psi\rangle\langle\psi|
\]

for pure states and evolve according to

\[
\rho' = U\rho U^\dagger.
\]

Density matrices are stored as a flattened row-major vector.

---

# Optimization Techniques

- Bitwise index manipulation
- Pair-wise amplitude updates
- Flattened memory layout
- Cache-friendly contiguous vectors
- Generic backend dispatch
- Matrix-free gate application
- Direct density matrix evolution without constructing full superoperators

---

# Example Workflow

```
Choose Representation

1. StateVector
2. Density Matrix
```

Construct a circuit

```
H 0
CX 0 1
RZ 1 1.5708
```

Execute

```
execute(circuit, backend)
```

Output

- Final statevector
- Measurement probabilities

or

- Final density matrix
- Partial trace (optional)

---

# Current Capabilities

1. Statevector simulation

2. Density matrix simulation

3. Generic backend architecture

4. Measurement

5. Partial trace

6. Efficient gate implementations

7. Circuit abstraction (HIR)

---

# Planned Features

- Noise models (Kraus operators)
- Mixed-state initialization
- Quantum channels
- OpenQASM parser
- OpenQASM export
- Expectation value computation
- SIMD optimizations
- Parallel execution (Rayon)
- GPU acceleration
- Tensor-network simulation
- Benchmark suite against Qiskit Aer and QuEST

---

# Build

```bash
cargo build --release
```

---

# Run

```bash
cargo run
```

---

# Requirements

- Rust (stable)
- Cargo
- num-complex

---

# License

This project is released under the MIT License.

---

# Acknowledgements

This simulator was developed as a systems-oriented quantum computing project with an emphasis on efficient quantum state simulation, modular software architecture, and extensibility toward future support for noisy quantum computation.
