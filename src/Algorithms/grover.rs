// use crate::gates::cnot::cnot::cnotgate;
// use crate::gates::h::h::hgate;
// use crate::gates::x::x::xgate;
// use crate::measurement::measurement::{measure, measure_all};
// use crate::representation::index_to_bin;
// use crate::state_vector::statevector::StateVector;
// use std::f64::consts::PI;
// use std::io;
// pub fn apply_diffusion(sv: &mut StateVector) {
//     let n = sv.n;

//     // 1) H on all qubits
//     for i in 0..n {
//         hgate(sv, i);
//     }

//     // 2) X on all qubits
//     for i in 0..n {
//         xgate(sv, i);
//     }

//     // 3) H on last qubit
//     let target = n - 1;
//     hgate(sv, target);

//     // 4) MCX (controls = 0..n-2, target = n-1)
//     let controls: Vec<usize> = (0..(n - 1)).collect();
//     cnotgate(sv, &controls, target);

//     // 5) H on last qubit
//     hgate(sv, target);

//     // 6) X on all qubits
//     for i in 0..n {
//         xgate(sv, i);
//     }

//     // 7) H on all qubits
//     for i in 0..n {
//         hgate(sv, i);
//     }
// }
// /// Grover Oracle (Qiskit-equivalent, little-endian)
// pub fn apply_oracle(sv: &mut StateVector, target: &str) {
//     let n = sv.n;
//     let target_bits: Vec<char> = target.chars().collect();

//     // 1) Apply X where target bit = '0'
//     // Qiskit: qc.x(i)
//     for i in 0..n {
//         if target_bits[i] == '0' {
//             xgate(sv, i);
//         }
//     }

//     // 2) H on last qubit (same as qc.h(n-1))
//     let target_qubit = n - 1;
//     hgate(sv, target_qubit);

//     // 3) MCX with controls = 0..n-2, target = n-1
//     apply_mcx(sv, n);

//     // 4) H again
//     hgate(sv, target_qubit);

//     // 5) Undo X
//     for i in 0..n {
//         if target_bits[i] == '0' {
//             xgate(sv, i);
//         }
//     }
// }

// /// MCX using your generalized cnotgate (multi-control X)
// fn apply_mcx(sv: &mut StateVector, n: usize) {
//     let target = n - 1;
//     let controls: Vec<usize> = (0..(n - 1)).collect();

//     cnotgate(sv, &controls, target);
// }
// /// Compute theta = arcsin(sqrt(t / N))
// /// where N = 2^n
// pub fn compute_theta(n: usize, t: usize) -> f64 {
//     let n_states = (1 << n) as f64; // N = 2^n
//     let ratio = t as f64 / n_states;

//     ratio.sqrt().asin()
// }

// /// Compute number of Grover iterations:
// /// floor(pi / (4 * theta))
// pub fn compute_iterations(n: usize, t: usize) -> usize {
//     let theta = compute_theta(n, t);

//     (PI / (4.0 * theta)).floor() as usize
// }
// /// Run Grover's Algorithm
// fn grover(sv: &mut StateVector, targets: &Vec<String>) {
//     let n = sv.n;

//     // Step 1: Superposition
//     for i in 0..n {
//         hgate(sv, i);
//     }

//     let m = targets.len();
//     let k = compute_iterations(n, m);

//     // Step 3: Grover loop
//     for _ in 0..k {
//         for t in targets {
//             apply_oracle(sv, t);
//         }

//         apply_diffusion(sv);
//     }
// }

// pub fn run_grover() {
//     let mut input = String::new();
//     println!("Enter number of qubits:");
//     io::stdin().read_line(&mut input).unwrap();
//     let n: usize = input.trim().parse().unwrap_or(0);
//     input.clear();

//     println!("Enter the target states (Big endian):");
//     io::stdin().read_line(&mut input).unwrap();

//     let targets: Vec<String> = input
//         .trim()
//         .split_whitespace()
//         .map(|s| s.chars().rev().collect())
//         .collect();

//     input.clear();

//     // Initialize |0...0>
//     let mut sv = StateVector::new_zero(n);

//     // Run Grover
//     grover(&mut sv, &targets);
//     // Step 4: Measurement
//     let n = sv.n;
//     let size = 1 << n;

//     let shots = 1024; // or input
//     let mut counts = vec![0usize; size];

//     for _ in 0..shots {
//         let res = measure(&sv);
//         counts[res] += 1;
//     }
//     measure_all(&sv);

//     println!("\nMeasured probabilities:");

//     for i in 0..size {
//         if counts[i] > 0 {
//             let prob = counts[i] as f64 / shots as f64;
//             println!("|{}> : {:.5}", index_to_bin(i, n), prob);
//         }
//     }
// }
