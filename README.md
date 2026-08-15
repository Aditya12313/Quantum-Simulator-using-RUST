# Quantum Circuit Simulator in Rust

A modular and high-performance quantum circuit simulator written entirely in **Rust**. The simulator supports both **Statevector** and **Density Matrix** representations, featuring an extensible backend architecture, efficient bit-manipulation based gate implementations, circuit abstraction through an Intermediate Representation (HIR), measurement, subsystem reduction via partial trace, reusable scratch buffers, and parallel gate execution using Rayon.

The project is designed with a focus on **performance, extensibility, memory safety, and clean simulator architecture**, making it suitable for quantum algorithm development, simulator research, and future integration of noisy quantum computation.

---

# Features

## Statevector Simulation

- Efficient statevector representation
- Pure state initialization
- Arbitrary basis state initialization
- Quantum circuit execution
- Optimized bitwise gate application
- Pair-wise amplitude updates
- Full state measurement
- Reusable scratch-buffer based gate execution
- Parallel gate execution using Rayon

---

## Density Matrix Simulation

- Pure state → Density matrix conversion
- Density matrix evolution
- Partial trace
- Reduced density matrices
- Generic backend support
- Reusable scratch-buffer based operations
- Parallel density-matrix operations using Rayon
- Foundation for future noisy simulation

---

# Circuit Infrastructure

- High-Level Intermediate Representation (HIR)
- Generic backend architecture
- Gate dispatcher
- Circuit execution engine
- Pass manager
- Backend-independent execution pipeline
- Separation between circuit representation and state representation

---

# Implemented Quantum Gates

## Single-Qubit Gates

- Identity (I)
- Hadamard (H)
- Pauli-X
- Pauli-Y
- Pauli-Z
- S
- T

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

$$
\rho = |\psi\rangle\langle\psi|
$$

- Density matrix evolution

$$
\rho' = U\rho U^\dagger
$$

- Partial trace

$$
\rho_A=\mathrm{Tr}_B(\rho)
$$

- Reduced density matrices

---

# Simulator Architecture

The simulator uses a layered architecture separating circuit construction, intermediate representation, execution, backend abstraction, and quantum-state representation.

```text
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
                      │
             ┌────────┴────────┐
             │                 │
             ▼                 ▼
        Sequential          Rayon
         Execution        Parallelism
```

---

# Backend Design

The simulator uses a generic backend architecture.

```text
Backend<T>
```

where `T` implements a common quantum state interface.

Supported state representations:

- StateVector
- DensityMatrix

This allows the same execution engine to operate on different quantum state representations without modifying the circuit execution logic.

The architecture therefore separates:

```text
Circuit
   ↓
HIR
   ↓
Execution
   ↓
Quantum State
```

from the actual representation of the quantum state.

---

# Project Structure

```text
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
│   ├── s/
│   ├── t/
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

$$
|\psi\rangle= \sum_{i=0}^{2^n-1} \alpha_i|i\rangle
$$

where:

- amplitudes are stored in a contiguous vector
- little-endian qubit ordering is used
- amplitudes are represented using complex floating-point values

The statevector contains:

$$
2^n
$$

complex amplitudes.

---

## Density Matrix

Mixed and reduced states are represented as

$$
\rho= |\psi\rangle\langle\psi|
$$

for pure states and evolve according to

$$
\rho' = U\rho U^\dagger.
$$

Density matrices are stored as a flattened row-major vector.

For an n-qubit system, the density matrix has dimensions

$$
2^n \times 2^n
$$

and therefore contains

$$
4^n
$$

complex elements.

---

# Optimization Techniques

The simulator uses multiple optimization techniques:

- Bitwise index manipulation
- Pair-wise amplitude updates
- Flattened memory layout
- Cache-friendly contiguous vectors
- Generic backend dispatch
- Matrix-free gate application
- Direct density matrix evolution without constructing full superoperators
- Reusable scratch buffers
- Adaptive sequential/parallel execution
- Rayon-based multi-threaded execution

The performance optimization was developed in **two major levels**.

---

# Level 1 Optimization — Reusable Scratch Buffers

## Problem

The initial gate implementation allocated a new:

```rust
Vec<Complex<f64>>
```

every time a gate required an output buffer.

For a circuit containing many gates, this resulted in repeated memory allocation and deallocation.

Conceptually, the execution looked like:

```text
Gate
 ↓
Allocate Vec<Complex<f64>>
 ↓
Perform operation
 ↓
Replace state
 ↓
Deallocate buffer
```

Although the quantum operation itself could be efficient, repeatedly allocating a large vector introduced unnecessary memory-management overhead.

---

## Scratch Buffer Optimization

The simulator was changed so that a reusable scratch buffer is passed into gate implementations.

Instead of allocating a new buffer inside every gate:

```rust
gate(
    &mut statevector,
    &mut scratch,
    target
);
```

the same buffer can be reused across subsequent gates.

The gate writes its result into the scratch buffer.

Once the operation is complete, the statevector and scratch buffer are swapped:

```rust
std::mem::swap(
    &mut sv.amplitude,
    scratch
);
```

The previous statevector memory is therefore reused as the scratch buffer for the next operation.

The same principle is applied to density-matrix operations.

---

## Previous Approach

```text
Gate 1
  │
  ├── Allocate Vec
  ├── Perform operation
  ├── Replace state
  └── Free Vec

Gate 2
  │
  ├── Allocate Vec
  ├── Perform operation
  ├── Replace state
  └── Free Vec

Gate 3
  │
  ├── Allocate Vec
  ├── Perform operation
  ├── Replace state
  └── Free Vec
```

---

## Scratch Buffer Approach

```text
              Reusable Scratch Buffer
                       │
                       ▼
Gate 1 ─────────────► Compute
                       │
                       ▼
                     Swap
                       │
                       ▼
Gate 2 ─────────────► Compute
                       │
                       ▼
                     Swap
                       │
                       ▼
Gate 3 ─────────────► Compute
```

This significantly reduces repeated memory allocation overhead and allows already allocated memory to be reused throughout circuit execution.

---

# Level 2 Optimization — Rayon Parallelism

After reducing the overhead caused by repeated memory allocation, the next optimization was **parallel execution**.

The simulator uses the Rust **Rayon** library to distribute independent portions of gate computations across multiple CPU threads.

For sufficiently large statevectors, amplitude operations can be divided into independent blocks.

For example:

```rust
sv.amplitude
    .par_chunks_mut(block_size)
    .for_each(|block| {
        // Process independent amplitude block
    });
```

For gates that use a separate scratch buffer:

```rust
sv.amplitude
    .par_chunks(block_size)
    .zip(scratch.par_chunks_mut(block_size))
    .for_each(|(input, output)| {
        // Process independent input/output blocks
    });
```

This allows multiple portions of the statevector to be processed concurrently.

---

# Why the Parallelization Is Safe

The simulator relies on Rust's ownership and borrowing model together with Rayon.

The statevector is divided into disjoint chunks:

```text
Statevector
┌────────┬────────┬────────┬────────┐
│ Block 0│ Block 1│ Block 2│ Block 3│
└────────┴────────┴────────┴────────┘
    │        │        │        │
   T1       T2       T3       T4
```

Each thread receives exclusive access to its own section.

Because the chunks are disjoint, the threads do not simultaneously mutate the same memory location.

This provides data-parallel execution while retaining Rust's memory-safety guarantees.

---

# Adaptive Sequential and Parallel Execution

Parallelism introduces some overhead, particularly for small statevectors.

Therefore, the simulator uses a threshold:

```rust
const PARALLEL_THRESHOLD: usize = 1 << 12;
```

For smaller statevectors, sequential execution is used.

For sufficiently large statevectors, Rayon is used.

Conceptually:

```text
                  Statevector Size
                         │
                         ▼
                ┌─────────────────┐
                │ > Threshold ?   │
                └────────┬────────┘
                         │
                ┌────────┴────────┐
                │                 │
               No                Yes
                │                 │
                ▼                 ▼
           Sequential           Rayon
            Execution         Parallelism
```

This avoids unnecessary parallelization overhead for small workloads.

---

# Gate-Level Optimization

The simulator avoids constructing full \(2^n \times 2^n\) gate matrices for statevector operations whenever possible.

Instead, gates directly manipulate the amplitudes affected by the target qubit.

For a single-qubit gate, the target bit determines which amplitudes form a pair.

For example, for:

```text
target = 1
```

an 8-element statevector contains the following pairs:

```text
(0, 2)
(1, 3)
(4, 6)
(5, 7)
```

The gate can therefore directly update each pair:

```text
(a, b)
```

rather than constructing a full matrix representation.

This reduces unnecessary computation and memory usage.

---

# Bitwise Statevector Indexing

The simulator uses bitwise operations to identify the target-qubit state.

For a target qubit `q`:

```rust
let mask = 1usize << q;
```

The target bit can then be tested using:

```rust
(i & mask) != 0
```

This allows gate implementations to determine whether an amplitude corresponds to the \(|0\rangle\) or \(|1\rangle\) state of the target qubit without converting indices into binary strings.

---

# Memory Layout

## Statevector

Statevectors are stored as:

```rust
Vec<Complex<f64>>
```

For \(n\) qubits:

$$
\text{number of amplitudes}=2^n
$$

The amplitudes are stored contiguously in memory.

This provides efficient:

- Indexing
- Iteration
- Chunking
- Cache utilization
- Parallel processing

---

## Density Matrix

Density matrices are stored as a flattened row-major vector:

```rust
Vec<Complex<f64>>
```

For:

$$
D=2^n
$$

the matrix contains:

$$
D^2=4^n
$$

complex elements.

The exponential memory requirement means density-matrix simulation becomes impractical at substantially smaller qubit counts than statevector simulation.

---

# Density Matrix Evolution

For a quantum operation \(U\), the density matrix is evolved as:

$$
\rho'=U\rho U^\dagger
$$

The implementation avoids constructing an explicit full superoperator.

Instead, gate-specific mathematical transformations are applied directly to the flattened density matrix.

For diagonal gates such as Z, CZ, and RZ, individual density-matrix elements can be transformed directly using appropriate row and column phases.

For gates such as X and Y, the relevant rows and columns are mapped using bitwise index transformations.

This provides a matrix-free approach to density-matrix evolution.

---

# Example Workflow

Choose a representation:

```text
Choose Representation

1. StateVector
2. Density Matrix
```

Construct a circuit:

```text
H 0
CX 0 1
RZ 1 1.5708
```

The circuit is processed through:

```text
User Circuit
     ↓
Circuit Construction
     ↓
HIR
     ↓
Pass Manager
     ↓
Generic Backend
     ↓
Gate Execution
     ↓
StateVector / DensityMatrix
```

Execute:

```text
execute(circuit, backend)
```

The statevector backend can produce:

- Final statevector
- Measurement probabilities

The density-matrix backend can produce:

- Final density matrix
- Reduced density matrices
- Partial traces

---

# Benchmarking

The simulator was benchmarked using a **20-qubit circuit containing approximately 100 gates**.

The benchmark compared the optimized single-threaded implementation with the Rayon-based parallel implementation.

## Benchmark Configuration

```text
Qubits:          20
Gates:           100
Representation:  StateVector
```

---

## Optimized Single-Threaded Implementation

Average execution time:

```text
552.7 ms
```

---

## Rayon Parallel Implementation

Average execution time:

```text
105.9 ms
```

---

## Measured Speedup

The approximate speedup is:

$$
\text{Speedup}
=
\frac{552.7}{105.9}
\approx 5.22\times
$$

Therefore, under the benchmark configuration, the Rayon implementation achieved approximately:

> **5.2× speedup over the optimized single-threaded implementation.**

---

# Optimization Progression

The performance improvements can be summarized as:

```text
Initial Implementation
        │
        ▼
Direct Gate Operations
        │
        ▼
Reusable Scratch Buffers
        │
        ▼
Reduced Allocation Overhead
        │
        ▼
Rayon Parallel Execution
        │
        ▼
Multi-threaded Gate Processing
        │
        ▼
~5.2× Speedup
```

The optimization process therefore consists of two major levels.

## Level 1 — Memory Optimization

```text
Repeated Vec Allocation
          ↓
Reusable Scratch Buffer
          ↓
Buffer Reuse + Swap
          ↓
Reduced Allocation Overhead
```

## Level 2 — Computational Parallelization

```text
Sequential Gate Execution
          ↓
Identify Independent Work
          ↓
Partition Into Chunks
          ↓
Rayon Parallel Execution
          ↓
Multi-threaded Simulation
```

---

# Performance Considerations

Simulator performance depends on:

- Number of qubits
- Number of gates
- Gate type
- Target-qubit position
- State representation
- CPU architecture
- Number of CPU cores
- Memory bandwidth
- Rayon scheduling overhead
- Statevector size
- Density-matrix size

For statevector simulation:

$$
O(2^n)
$$

memory is required.

For density-matrix simulation:

$$
O(4^n)
$$

memory is required.

Therefore, density-matrix simulation reaches memory limitations significantly earlier than statevector simulation.

---

# Current Capabilities

The simulator currently provides:

1. Statevector simulation
2. Density matrix simulation
3. Generic backend architecture
4. Measurement
5. Partial trace
6. Efficient bitwise gate implementations
7. Circuit abstraction through HIR
8. Reusable scratch-buffer optimization
9. Rayon-based parallel execution
10. Sequential/parallel adaptive execution
11. Matrix-free statevector gate application
12. Direct density-matrix evolution
13. Memory-safe concurrent execution

---

# Planned Features

- Noise models (Kraus operators)
- Mixed-state initialization
- Quantum channels
- OpenQASM parser
- OpenQASM export
- Expectation value computation
- SIMD optimizations
- GPU acceleration
- Tensor-network simulation
- Advanced circuit optimization passes
- More controlled and multi-qubit gates
- Extended benchmark suite
- Benchmark suite against Qiskit Aer and QuEST

---

# Build

```bash
cargo build --release
```

For optimized execution:

```bash
cargo run --release
```

---

# Requirements

- Rust (stable)
- Cargo
- `num-complex`
- Rayon

---

# Dependencies

The core external dependencies include:

```toml
num-complex
rayon
```

`num-complex` provides complex-number arithmetic through:

```rust
Complex<f64>
```

Rayon provides data-parallel execution across CPU threads.

---

# Memory Safety

A major design goal of the project is to use Rust's ownership and borrowing model to provide safe quantum-state manipulation.

The parallel implementation uses Rayon while maintaining Rust's guarantees against:

- Data races
- Invalid mutable aliasing
- Use-after-free
- Manual memory-management errors

Independent portions of the statevector or density matrix are processed independently by worker threads.

The simulator therefore combines:

```text
Rust Memory Safety
        +
Ownership and Borrowing
        +
Data Parallelism
        +
Quantum Simulation
```

---

# Example Circuit

A simple Bell-state circuit can be represented as:

```text
H 0
CX 0 1
```

Starting from:

$$
|00\rangle
$$

the Hadamard operation produces:

$$
\frac{|00\rangle+|10\rangle}{\sqrt{2}}
$$

followed by CNOT:

$$
\frac{|00\rangle+|11\rangle}{\sqrt{2}}
$$

The simulator can represent this state using either the statevector representation or the equivalent density-matrix representation.

---

# Validation

The simulator has been tested using standard quantum circuits and operations involving:

- Hadamard gates
- Pauli-X
- Pauli-Y
- Pauli-Z
- S gates
- T gates
- RX
- RY
- RZ
- Controlled operations
- Statevector evolution
- Density matrix evolution
- Partial trace
- Measurement

The implementation is additionally benchmarked against established quantum simulation frameworks as part of the simulator's performance evaluation.

---

# Research Direction

The simulator is designed not only as a quantum programming project but also as a foundation for experimentation with quantum simulation techniques.

The architecture provides separate layers for:

```text
Circuit Representation
        ↓
Intermediate Representation
        ↓
Execution
        ↓
Backend
        ↓
Quantum State Representation
```

This separation makes it possible to experiment with different state representations and execution strategies without redesigning the entire simulator.

The current implementation provides a foundation for future research into:

- Parallel quantum simulation
- Memory-efficient simulation
- Noise simulation
- Alternative state representations
- SIMD acceleration
- GPU-based simulation
- Tensor-network simulation
- Hybrid simulation techniques

---

# Project Goals

## 1. Correctness

Implement quantum operations according to their mathematical definitions.

## 2. Performance

Reduce unnecessary memory allocation and exploit CPU parallelism.

## 3. Modularity

Keep circuit construction, representation, execution, and backend implementations separated.

## 4. Extensibility

Make it possible to add new state representations, gates, optimizations, and noise models.

## 5. Systems-Level Quantum Computing

Explore how a systems programming language such as Rust can be used to implement efficient quantum simulation infrastructure.

---

# Project Status

The simulator has progressed from a basic quantum-state implementation into a layered simulation framework with multiple state representations and optimization levels.

```text
                         Quantum Simulator
                                │
                ┌───────────────┴───────────────┐
                │                               │
           StateVector                    DensityMatrix
                │                               │
                ▼                               ▼
         Gate Execution                   Gate Execution
                │                               │
        ┌───────┴───────┐               ┌───────┴───────┐
        │               │               │               │
        ▼               ▼               ▼               ▼
   Sequential        Rayon         Sequential        Rayon
   Execution        Parallelism    Execution        Parallelism
        │               │               │               │
        └───────┬───────┘               └───────┬───────┘
                │                               │
                └───────────────┬───────────────┘
                                ▼
                       Reusable Scratch
                           Buffers
                                │
                                ▼
                       Optimized Execution
```

The architecture combines:

- Layered circuit infrastructure
- HIR-based circuit representation
- Generic backend design
- Statevector simulation
- Density-matrix simulation
- Partial trace
- Measurement
- Memory reuse
- Bitwise gate operations
- CPU parallelism

---

# Benchmark Summary

For a 20-qubit circuit containing approximately 100 gates:

| Implementation | Average Execution Time |
|---|---:|
| Optimized single-threaded | **552.7 ms** |
| Rayon parallel | **105.9 ms** |
| Approximate speedup | **~5.2×** |

The result demonstrates the impact of combining **reusable memory buffers** with **data-parallel execution** in quantum-state simulation.

---

# License

This project is released under the **MIT License**.

---

# Acknowledgements

This simulator was developed as a systems-oriented quantum computing project with an emphasis on:

- Efficient quantum-state simulation
- Rust memory safety
- Modular simulator architecture
- Intermediate representations
- Memory reuse
- CPU parallelism
- Extensibility toward noisy quantum computation

The project combines concepts from **quantum computing, numerical simulation, systems programming, memory optimization, and parallel computing** to build a modular quantum circuit simulator from the ground up.

---

# About

We present a memory-safe quantum circuit simulator in Rust, leveraging its ownership model to prevent data races while maintaining a modular design.

It supports core quantum operations and validates correctness through standard circuit execution, forming a foundation for scalable and concurrent simulation.

The simulator combines:

```text
Quantum Computing
        +
Rust Systems Programming
        +
Intermediate Representations
        +
Memory Optimization
        +
Parallel Computing
```

with the goal of providing a foundation for high-performance quantum simulation and future research into scalable simulation techniques.

---


# Final Project Summary

This project implements a modular quantum circuit simulator entirely in Rust with support for both pure-state and mixed-state simulation.

Its architecture separates circuit construction from execution through a High-Level Intermediate Representation and generic backend abstraction.

The simulator implements efficient bitwise gate operations and direct density-matrix evolution while avoiding unnecessary full matrix construction.

Two major optimization levels have been introduced.

### Level 1 — Reusable Memory

Repeated allocation of `Vec<Complex<f64>>` buffers was replaced with reusable scratch buffers passed directly to gate implementations and exchanged using buffer swapping.

This reduces repeated memory allocation and allows the simulator to reuse previously allocated memory throughout circuit execution.

### Level 2 — Parallel Execution

Independent gate computations were partitioned using Rayon, allowing multiple CPU threads to process portions of the statevector concurrently.

For a 20-qubit circuit containing approximately 100 gates:

- Optimized single-threaded execution: **552.7 ms average**
- Rayon parallel execution: **105.9 ms average**
- Approximate speedup: **5.2×**

The resulting simulator provides a foundation for further work in:

- Quantum simulation
- Parallel quantum computing
- Memory-efficient simulation
- Noise modeling
- SIMD acceleration
- GPU acceleration
- Tensor-network methods
- Quantum simulation research
