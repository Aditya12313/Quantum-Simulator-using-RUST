# Quantum Circuit Simulator in Rust

This repository contains a memory-safe, efficient, and robust Quantum Circuit Simulator built entirely from scratch in Rust. Designed with a focus on core quantum mechanical principles, the simulator provides a transparent and high-performance environment for state vector manipulation, gate-level operations, and probabilistic quantum measurement. 

By leveraging Rust's stringent memory safety guarantees and low-level control, the simulator achieves highly optimized bit-level implementations of quantum operations, ensuring mathematical correctness and reliability for technical research and educational exploration.

## Features & Implementation

### 1. State Vector Representation
In quantum mechanics, the state of an $n$-qubit system is mathematically represented by a complex vector in a $2^n$-dimensional Hilbert space. This simulator models the exact quantum state using a dense state vector.
- **Mathematical Representation**: The state vector is stored continuously in memory as a vector of `Complex<f64>` amplitudes. This double-precision representation ensures numerical stability during repeated unitary transformations.
- **Exponential Scaling**: A key consideration in exact simulation is memory complexity. An $n$-qubit system requires tracking exactly $2^n$ complex amplitudes. As the qubit count increases linearly, the memory requirement scales exponentially.
- **Bit Manipulation & Extraction**: Quantum basis states are indexed directly using integers from $0$ to $2^n - 1$. To determine if a specific qubit $q$ is in the state $|1\rangle$ for a given integer index `i`, efficient bitwise operations are employed: `(i >> q) & 1 == 1`. This isolates the target bit rapidly without the computational overhead of converting indices to binary strings, yielding significant performance gains during large-scale matrix operations.
- **Initialization & Normalization**: The state can be deterministically initialized to the ground state $|00\dots0\rangle$ or any arbitrary superposition of basis states. Inherent utilities continuously verify state normalization, ensuring that the sum of the squared magnitudes of all amplitudes strictly equals $1$.

### 2. Quantum Gates (Unitary Transformations)
Quantum gates act as unitary matrices that reversibly evolve the quantum state. To avoid the massive overhead of dense matrix multiplication, this simulator implements gates as in-place amplitude updates utilizing optimized bit-level routing.

- **Single-Qubit Gates**:
  - **X Gate**: Flips the target bit by swapping amplitudes of states where the bit is `0` with states where the bit is `1` (`i` and `i ^ (1 << target)`).
  - **Y Gate**: Applies a complex phase of $i$ or $-i$ while swapping amplitudes, modeling the Pauli-Y rotation.
  - **Z Gate**: Applies a $-1$ phase flip to the amplitude conditionally if the target bit is `1` (`(i >> target) & 1 == 1`).
  - **H Gate (Hadamard)**: Creates superposition by mixing amplitudes of $i$ and $j = i \oplus (1 \ll \text{target})$ with weights of $1/\sqrt{2}$, applying a $-1$ phase if the target bit was `1`.
- **Parameterized Rotation Gates**:
  - **Rx, Ry, Rz Gates**: Apply continuous unitary rotation matrices defined by an arbitrary angle $\theta$ to the respective basis pairs, facilitating nuanced phase exploration.
- **Multi-Qubit Controlled Gates**:
  - **CNOT Gate**: Flips the target bit only if all specified control bits evaluate to `1`, utilizing bitwise AND tracking. This is implemented as a generalized Multi-Controlled X (MCX) gate.
  - **CZ Gate**: Applies a $-1$ phase flip if and only if both the control and target bits evaluate to `1`.
  - **CSWAP Gate (Fredkin)**: Swaps the amplitudes of two target qubits conditionally based on the state of a control qubit.

### 3. Quantum Measurement
The measurement module bridges the continuous, deterministic evolution of the quantum state with the discrete, probabilistic nature of classical observations.
- **The Born Rule**: The simulator accurately models state collapse according to the Born rule, which states that the probability of measuring any specific basis state $i$ is exactly equal to the squared magnitude of its complex amplitude ($P_i = |\alpha_i|^2$).
- **Probabilistic State Collapse**: To simulate a measurement event, a uniform random floating-point number $r \in [0, 1)$ is generated. The algorithm computes a running cumulative sum of the state probabilities $P_i$. The iteration terminates the moment the cumulative sum strictly exceeds $r$. This robustly maps the continuous random interval to discrete quantum outcomes proportionally to their exact probability weightings.
- **Exact State vs. Sampling**: While the internal simulator maintains the exact continuous state vector (with infinite precision up to `f64` limits), the `sample_counts` function mimics physical quantum hardware by executing multiple independent "shots" to construct a statistical distribution of discrete outcomes.
- **Data Export**: Resulting measurement distributions and corresponding bitstrings are systematically exported to CSV formats for further analytical post-processing.

### 4. Verification via Quantum Algorithms
To rigorously validate the mathematical correctness of the simulator—specifically testing superposition, entanglement, interference, and measurement collapse—foundational quantum algorithms were implemented and successfully executed.

- **Grover's Algorithm**: This algorithm demonstrates *amplitude amplification* and *quantum interference*. By successfully executing Grover's search, we verify the accurate functioning of the Hadamard transform, multi-controlled X gates (critical for the Oracle and Diffusion operators), and the overall phase kickback mechanism.
- **Quantum Teleportation**: This algorithm demonstrates *quantum entanglement* and *state transfer*. Its successful execution validates the correct application of Bell state preparation, partial measurement (collapsing only a subset of qubits and correctly updating the remaining state vector), and classically-conditioned gate application (applying $X$ and $Z$ corrections based on Alice's classical measurement bits).

## Performance & Design Considerations

- **Precision vs. Speed**: The simulator strictly utilizes double precision (`f64`) for both real and imaginary components. This prioritizes analytical accuracy and numerical stability for deep circuits over absolute speed.
- **Memory Complexity**: The dense state vector approach requires $\mathcal{O}(2^n)$ memory. While this allows for exact simulation and arbitrary gate application without truncation errors, it fundamentally limits the maximum number of qubits bounded by available system RAM (e.g., ~16 GB RAM can simulate ~30 qubits).
- **Bitwise Advantage**: By eschewing expensive string parsing and dense matrix multiplications in favor of in-place bitwise amplitude swaps, the simulation latency per gate scales efficiently with respect to the state vector size.

## Future Improvements

As the simulator evolves, the following enhancements are planned to expand its capabilities:
- **Parallelization**: Implementing multi-threading (via tools like Rayon) for amplitude updates to drastically reduce execution time for large $n$.
- **Hardware Acceleration**: Migrating intensive state vector tensor contractions to GPU compute environments.
- **Sparse State Vectors**: Introducing sparse matrix representations to simulate highly structured circuits with significantly reduced memory footprints.
- **Noise Modeling**: Adding decoherence and quantum channel models (e.g., bit-flip, phase-damping) to simulate realistic, imperfect quantum hardware (NISQ environments).

## Running the Simulator

Ensure you have Rust and Cargo installed. To run the simulator:
```sh
cargo run
```
