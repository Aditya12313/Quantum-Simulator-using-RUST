# Quantum Simulator Algorithm Authoring Guide

This document describes how to write new quantum algorithms (for example
Deutsch--Jozsa, Bernstein--Vazirani, QFT, etc.) so that they execute
correctly on this simulator.

------------------------------------------------------------------------

# General Structure

Every algorithm file should expose a single public entry function, for
example:

``` rust
pub fn run_algorithm() {
    ...
}
```

The algorithm is responsible for:

1.  Creating the initial `StateVector`
2.  Applying quantum gates
3.  Measuring (if required)
4.  Printing or returning results

------------------------------------------------------------------------

# StateVector

## Initialize to \|0...0\>

``` rust
let mut sv = StateVector::new_zero(n);
```

Creates an n-qubit register initialized to

    |00...0>

------------------------------------------------------------------------

## Initialize from basis states

``` rust
let mut sv = StateVector::from_basis_states(
    n,
    vec![basis_index]
);
```

Example:

``` rust
StateVector::from_basis_states(3, vec![5]);
```

creates

    |101>

------------------------------------------------------------------------

# Gate API

All gates mutate the statevector.

## Hadamard

``` rust
hgate(&mut sv, target);
```

------------------------------------------------------------------------

## Pauli-X

``` rust
xgate(&mut sv, target);
```

------------------------------------------------------------------------

## Pauli-Y

``` rust
ygate(&mut sv, target);
```

------------------------------------------------------------------------

## Pauli-Z

``` rust
zgate(&mut sv, target);
```

------------------------------------------------------------------------

## Rotation Gates

``` rust
rxgate(&mut sv, target, theta);
rygate(&mut sv, target, theta);
rzgate(&mut sv, target, theta);
```

Example

``` rust
rzgate(&mut sv, 0, PI/2.0);
```

------------------------------------------------------------------------

## CNOT / Multi-Control X

``` rust
cnotgate(
    &mut sv,
    &[control1, control2, ...],
    target
);
```

Examples

``` rust
cnotgate(&mut sv, &[0], 1);
```

``` rust
cnotgate(&mut sv, &[0,1], 2);
```

------------------------------------------------------------------------

## Controlled-Z

``` rust
czgate(
    &mut sv,
    control,
    target
);
```

------------------------------------------------------------------------

## Controlled-SWAP

``` rust
cswap_gate(
    &mut sv,
    control,
    &[target1, target2]
);
```

------------------------------------------------------------------------

# Measurement

Single-shot measurement

``` rust
let outcome = measure(&sv);
```

Measure all amplitudes

``` rust
measure_all(&sv);
```

------------------------------------------------------------------------

# Classical Processing

Measurement results are classical integers.

Example

``` rust
let outcome = measure(&sv);

let bit0 = (outcome >> 0) & 1;
let bit1 = (outcome >> 1) & 1;
```

------------------------------------------------------------------------

# Typical Algorithm Template

``` rust
pub fn run_algorithm() {

    let n = ...;

    let mut sv = StateVector::new_zero(n);

    // State preparation

    // Quantum gates

    // Oracle / subroutines

    // Measurement

    let result = measure(&sv);

    measure_all(&sv);
}
```

------------------------------------------------------------------------

# Rules

-   Operate only on `StateVector`.
-   All gate calls take `&mut StateVector`.
-   Gate order is the execution order.
-   Classical logic should use measurement results only.
-   Do not manipulate amplitudes directly unless implementing a new
    primitive gate.
-   Reuse existing gate implementations instead of duplicating logic.
-   For reusable routines (oracle, diffusion, Bell state, etc.), create
    helper functions.

------------------------------------------------------------------------

# Available Gate Set

-   H
-   X
-   Y
-   Z
-   RX
-   RY
-   RZ
-   CX (supports multiple controls)
-   CZ
-   CSWAP

These primitives are sufficient to implement algorithms such as:

-   Deutsch--Jozsa
-   Bernstein--Vazirani
-   Grover
-   Quantum Teleportation
-   Superdense Coding
-   Quantum Fourier Transform
-   Phase Estimation
-   Simon's Algorithm
