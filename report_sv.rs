// /*
// Quantum simulator execute-only benchmark report

// Date: 2026-08-07
// Runs per completed row: 30
// Gates per circuit: 100
// Seed: 104372539623431
// Initial state: |000...0>
// Timed region: execute(...) only, matching the timing snippets in src/circuit/circuit.rs.
// Gate set used for random benchmark: H, X, Y, Z, S, T, RX, RY, RZ, CX, CZ.
// SWAP and CSWAP were intentionally excluded from the random benchmark.
// Fair-game uses the exact 20-qubit sequence requested later, including SWAP and CSWAP.

// STATEVECTOR - My Simulator
// | Qubits | Gates | Avg (ms) | Min (ms) | Max (ms) | Std Dev |
// |-------:|------:|---------:|---------:|---------:|--------:|
// | 10 | 100 | 0.072 | 0.066 | 0.115 | 0.009 |
// | 12 | 100 | 1.735 | 0.300 | 3.899 | 1.295 |
// | 14 | 100 | 3.304 | 2.412 | 4.512 | 0.646 |
// | 16 | 100 | 27.199 | 26.010 | 28.381 | 0.674 |
// | 18 | 100 | 122.187 | 117.704 | 132.926 | 3.554 |
// | 20 | 100 | 552.738 | 538.245 | 606.740 | 12.744 |
// | 22 | 100 | 2338.140 | 2143.232 | 2884.034 | 173.702 |

// DENSITY MATRIX - My Simulator
// | Qubits | Gates | Avg (ms) | Min (ms) | Max (ms) | Std Dev | Note |
// |-------:|------:|---------:|---------:|---------:|--------:|------|
// | 10 | 100 | 574.281 | 559.769 | 614.983 | 14.355 | |
// | 12 | 100 | 63698.191 | 8790.574 | 1638370.452 | 292409.699 | One run was a large outlier. |
// | 14 | 100 | N/A | N/A | N/A | N/A | Skipped by memory guard; density matrix is about 4 GiB before overhead. |
// | 16 | 100 | N/A | N/A | N/A | N/A | Skipped by memory guard; density matrix is about 64 GiB before overhead. |
// | 18 | 100 | N/A | N/A | N/A | N/A | Skipped by memory guard. |
// | 20 | 100 | N/A | N/A | N/A | N/A | Skipped by memory guard. |
// | 22 | 100 | N/A | N/A | N/A | N/A | Skipped by memory guard. |

// STATEVECTOR - Qiskit 2.3.0
// | Qubits | Gates | Avg (ms) | Min (ms) | Max (ms) | Std Dev |
// |-------:|------:|---------:|---------:|---------:|--------:|
// | 10 | 100 | 1.979 | 1.647 | 6.577 | 0.876 |
// | 12 | 100 | 2.777 | 2.415 | 3.737 | 0.373 |
// | 14 | 100 | 7.591 | 6.519 | 8.634 | 0.521 |
// | 16 | 100 | 131.568 | 118.669 | 155.612 | 9.806 |
// | 18 | 100 | 495.706 | 428.237 | 549.503 | 26.771 |
// | 20 | 100 | 1795.194 | 1529.571 | 2433.322 | 265.077 |
// | 22 | 100 | 6738.394 | 6298.079 | 7582.667 | 327.459 |

// DENSITY MATRIX - Qiskit 2.3.0
// | Qubits | Gates | Avg (ms) | Min (ms) | Max (ms) | Std Dev | Note |
// |-------:|------:|---------:|---------:|---------:|--------:|------|
// | 10 | 100 | 3598.989 | 3022.702 | 4402.925 | 353.633 | |
// | 12 | 100 | N/A | N/A | N/A | N/A | Timed out during 30-run benchmark after 15 minutes. |
// | 14 | 100 | N/A | N/A | N/A | N/A | Skipped; density matrix memory-heavy. |
// | 16 | 100 | N/A | N/A | N/A | N/A | Skipped; density matrix memory-heavy. |
// | 18 | 100 | N/A | N/A | N/A | N/A | Skipped; density matrix memory-heavy. |
// | 20 | 100 | N/A | N/A | N/A | N/A | Skipped; density matrix memory-heavy. |
// | 22 | 100 | N/A | N/A | N/A | N/A | Skipped; density matrix memory-heavy. |

// COMPARISON
// Speedup is Qiskit avg / My Simulator avg. Relative difference is
// (My Simulator avg - Qiskit avg) / Qiskit avg * 100.

// STATEVECTOR
// | Qubits | My Simulator Avg (ms) | Qiskit Avg (ms) | Speedup | Relative Difference |
// |-------:|----------------------:|----------------:|--------:|--------------------:|
// | 10 | 0.072 | 1.979 | 27.486x faster | -96.362% |
// | 12 | 1.735 | 2.777 | 1.601x faster | -37.523% |
// | 14 | 3.304 | 7.591 | 2.298x faster | -56.475% |
// | 16 | 27.199 | 131.568 | 4.837x faster | -79.327% |
// | 18 | 122.187 | 495.706 | 4.057x faster | -75.351% |
// | 20 | 552.738 | 1795.194 | 3.248x faster | -69.210% |
// | 22 | 2338.140 | 6738.394 | 2.882x faster | -65.301% |

// DENSITY MATRIX
// | Qubits | My Simulator Avg (ms) | Qiskit Avg (ms) | Speedup | Relative Difference |
// |-------:|----------------------:|----------------:|--------:|--------------------:|
// | 10 | 574.281 | 3598.989 | 6.267x faster | -84.043% |
// | 12 | 63698.191 | N/A | N/A | Qiskit timed out during 30-run benchmark. |

// FAIR-GAME - My Simulator StateVector
// | Qubits | Gates | Avg (ms) | Min (ms) | Max (ms) | Std Dev | Note |
// |-------:|------:|---------:|---------:|---------:|--------:|------|
// | 20 | 104 | 2811.494 | 2373.253 | 3147.418 | 160.829 | Exact user-provided gate sequence, including SWAP and CSWAP. |

// FAIR-GAME 2.0 - My Simulator StateVector
// | Qubits | Gates | Avg (ms) | Min (ms) | Max (ms) | Std Dev | Note |
// |-------:|------:|---------:|---------:|---------:|--------:|------|
// | 20 | 104 | 4770.358 | 2067.826 | 5890.352 | 1447.852 | Same exact gate sequence after reusable scratch-buffer optimization. |

// FAIR_GAME 3.0 - My Simulator StateVector
// | Qubits | Gates | Avg (ms) | Min (ms) | Max (ms) | Std Dev | Note |
// |-------:|------:|---------:|---------:|---------:|--------:|------|
// | 20 | 104 | 489.281 | 340.550 | 571.540 | 84.897 | Same exact sequence after explicit scratch clear path in every gate implementation. |

// final Fair_Game - My Simulator StateVector
// | Qubits | Gates | Avg (ms) | Min (ms) | Max (ms) | Std Dev | Note |
// |-------:|------:|---------:|---------:|---------:|--------:|------|
// | 20 | 100 | 464.783 | 325.373 | 530.742 | 74.043 | Final 100-gate sequence provided on 2026-08-08. |

// AFTER RAYON IMPLEMENTATION PROFILING - My Simulator StateVector
// | Qubits | Gates | Avg (ms) | Min (ms) | Max (ms) | Std Dev | Note |
// |-------:|------:|---------:|---------:|---------:|--------:|------|
// | 20 | 97 | 105.982 | 73.382 | 128.970 | 10.825 | Exact user-provided gate sequence from 2026-08-12 after Rayon implementation; list contains 97 operations as written. |
// */

// use quantum_sim::backend::backend::Backend;
// use quantum_sim::density_matrix::density_matrix::DensityMatrix;
// use quantum_sim::execution::execution::execute;
// use quantum_sim::ir::hir::{GateKind, HirCircuit, HirOp};
// use quantum_sim::pass_manager::passmanager::passmanager;
// use quantum_sim::state_vector::statevector::StateVector;
// use num_complex::Complex;
// use rand::rngs::StdRng;
// use rand::{Rng, SeedableRng};
// use std::env;
// use std::f64::consts::TAU;
// use std::time::Instant;

// const QUBITS: [usize; 7] = [10, 12, 14, 16, 18, 20, 22];
// const GATE_COUNT: usize = 100;
// const DEFAULT_RUNS: usize = 30;
// const DEFAULT_MAX_DM_QUBITS: usize = 12;
// const SEED: u64 = 0x5EED_2026_0807;

// #[derive(Clone, Copy)]
// struct Stats {
//     avg: f64,
//     min: f64,
//     max: f64,
//     std_dev: f64,
// }

// struct Row {
//     qubits: usize,
//     gates: usize,
//     stats: Option<Stats>,
//     note: Option<String>,
// }

// fn clone_circuit(circuit: &[HirOp]) -> Vec<HirOp> {
//     circuit
//         .iter()
//         .filter_map(|op| match op {
//             HirOp::Gate(gate) => Some(HirOp::Gate(gate.clone())),
//             HirOp::Measure(_) => None,
//         })
//         .collect()
// }

// fn distinct_pair(rng: &mut StdRng, n: usize) -> (usize, usize) {
//     let first = rng.gen_range(0..n);
//     let mut second = rng.gen_range(0..n);
//     while second == first {
//         second = rng.gen_range(0..n);
//     }
//     (first, second)
// }

// fn random_circuit(n: usize) -> Vec<HirOp> {
//     let mut rng = StdRng::seed_from_u64(SEED ^ ((n as u64) << 32) ^ GATE_COUNT as u64);
//     let mut circuit = Vec::with_capacity(GATE_COUNT);

//     for _ in 0..GATE_COUNT {
//         let op = match rng.gen_range(0..11) {
//             0 => HirCircuit::hir_rep(GateKind::H, vec![rng.gen_range(0..n)], vec![], vec![]),
//             1 => HirCircuit::hir_rep(GateKind::X, vec![rng.gen_range(0..n)], vec![], vec![]),
//             2 => HirCircuit::hir_rep(GateKind::Y, vec![rng.gen_range(0..n)], vec![], vec![]),
//             3 => HirCircuit::hir_rep(GateKind::Z, vec![rng.gen_range(0..n)], vec![], vec![]),
//             4 => HirCircuit::hir_rep(GateKind::S, vec![rng.gen_range(0..n)], vec![], vec![]),
//             5 => HirCircuit::hir_rep(GateKind::T, vec![rng.gen_range(0..n)], vec![], vec![]),
//             6 => HirCircuit::hir_rep(
//                 GateKind::RX,
//                 vec![rng.gen_range(0..n)],
//                 vec![],
//                 vec![rng.gen_range(0.0..TAU)],
//             ),
//             7 => HirCircuit::hir_rep(
//                 GateKind::RY,
//                 vec![rng.gen_range(0..n)],
//                 vec![],
//                 vec![rng.gen_range(0.0..TAU)],
//             ),
//             8 => HirCircuit::hir_rep(
//                 GateKind::RZ,
//                 vec![rng.gen_range(0..n)],
//                 vec![],
//                 vec![rng.gen_range(0.0..TAU)],
//             ),
//             9 => {
//                 let (control, target) = distinct_pair(&mut rng, n);
//                 HirCircuit::hir_rep(GateKind::CX, vec![target], vec![control], vec![])
//             }
//             _ => {
//                 let (control, target) = distinct_pair(&mut rng, n);
//                 HirCircuit::hir_rep(GateKind::CZ, vec![target], vec![control], vec![])
//             }
//         };
//         circuit.push(op);
//     }

//     circuit
// }

// fn fair_game_circuit() -> Vec<HirOp> {
//     vec![
//         HirCircuit::hir_rep(GateKind::H, vec![3], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![11], vec![3], vec![]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![7], vec![], vec![1.274]),
//         HirCircuit::hir_rep(GateKind::X, vec![15], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RY, vec![2], vec![], vec![0.891]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![4], vec![11], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![9], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![17], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![5], vec![], vec![2.513]),
//         HirCircuit::hir_rep(GateKind::Y, vec![1], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::SWAP, vec![6, 18], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![14], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![2], vec![14], vec![]),
//         HirCircuit::hir_rep(GateKind::Z, vec![8], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![19], vec![], vec![5.921]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![7], vec![10], vec![]),
//         HirCircuit::hir_rep(GateKind::X, vec![4], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RY, vec![13], vec![], vec![3.047]),
//         HirCircuit::hir_rep(GateKind::CSWAP, vec![8, 15], vec![0], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![16], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![11], vec![], vec![0.663]),
//         HirCircuit::hir_rep(GateKind::CX, vec![17], vec![5], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![18], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Y, vec![12], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![9], vec![2], vec![]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![6], vec![], vec![4.282]),
//         HirCircuit::hir_rep(GateKind::T, vec![10], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![1], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![19], vec![8], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![3], vec![], vec![1.912]),
//         HirCircuit::hir_rep(GateKind::Z, vec![5], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RY, vec![15], vec![], vec![5.104]),
//         HirCircuit::hir_rep(GateKind::SWAP, vec![2, 11], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::X, vec![13], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![6], vec![17], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![7], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![0], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![18], vec![10], vec![]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![4], vec![], vec![2.771]),
//         HirCircuit::hir_rep(GateKind::Y, vec![9], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![14], vec![], vec![4.601]),
//         HirCircuit::hir_rep(GateKind::CSWAP, vec![3, 16], vec![12], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![5], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![1], vec![8], vec![]),
//         HirCircuit::hir_rep(GateKind::RY, vec![19], vec![], vec![0.347]),
//         HirCircuit::hir_rep(GateKind::X, vec![2], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![11], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::SWAP, vec![7, 13], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![6], vec![15], vec![]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![18], vec![], vec![3.951]),
//         HirCircuit::hir_rep(GateKind::S, vec![4], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Y, vec![10], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![0], vec![], vec![5.662]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![17], vec![9], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![5], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![14], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![12], vec![1], vec![]),
//         HirCircuit::hir_rep(GateKind::RY, vec![16], vec![], vec![2.195]),
//         HirCircuit::hir_rep(GateKind::Z, vec![3], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::SWAP, vec![8, 19], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![11], vec![], vec![0.774]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![2], vec![13], vec![]),
//         HirCircuit::hir_rep(GateKind::X, vec![6], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![17], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![15], vec![], vec![4.833]),
//         HirCircuit::hir_rep(GateKind::CX, vec![10], vec![7], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![18], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Y, vec![5], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RY, vec![4], vec![], vec![1.551]),
//         HirCircuit::hir_rep(GateKind::CSWAP, vec![0, 14], vec![9], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![2], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![12], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![8], vec![16], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![19], vec![], vec![2.923]),
//         HirCircuit::hir_rep(GateKind::X, vec![1], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::SWAP, vec![3, 11], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![6], vec![], vec![5.284]),
//         HirCircuit::hir_rep(GateKind::CX, vec![13], vec![18], vec![]),
//         HirCircuit::hir_rep(GateKind::Y, vec![15], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![10], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RY, vec![7], vec![], vec![3.766]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![0], vec![5], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![9], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![2], vec![], vec![1.138]),
//         HirCircuit::hir_rep(GateKind::T, vec![11], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![16], vec![4], vec![]),
//         HirCircuit::hir_rep(GateKind::Z, vec![19], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::SWAP, vec![14, 17], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RY, vec![12], vec![], vec![5.447]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![6], vec![8], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![0], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::X, vec![18], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![13], vec![], vec![0.932]),
//         HirCircuit::hir_rep(GateKind::CX, vec![3], vec![15], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![2], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![10], vec![], vec![4.209]),
//         HirCircuit::hir_rep(GateKind::Y, vec![7], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CSWAP, vec![1, 11], vec![5], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![16], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![14], vec![9], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![6], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RY, vec![19], vec![], vec![2.687]),
//         HirCircuit::hir_rep(GateKind::CX, vec![8], vec![12], vec![]),
//         HirCircuit::hir_rep(GateKind::X, vec![4], vec![], vec![]),
//     ]
// }

// fn final_fair_game_circuit() -> Vec<HirOp> {
//     vec![
//         HirCircuit::hir_rep(GateKind::CZ, vec![1], vec![17], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![19], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Y, vec![0], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Z, vec![15], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Z, vec![19], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![14], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Y, vec![18], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::X, vec![15], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![1], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![14], vec![13], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![9], vec![], vec![0.791989]),
//         HirCircuit::hir_rep(GateKind::RX, vec![18], vec![], vec![3.954754]),
//         HirCircuit::hir_rep(GateKind::X, vec![3], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::X, vec![7], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![14], vec![], vec![0.109680]),
//         HirCircuit::hir_rep(GateKind::S, vec![14], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![11], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Y, vec![14], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![11], vec![], vec![0.871382]),
//         HirCircuit::hir_rep(GateKind::X, vec![4], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![10], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![11], vec![3], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![18], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![9], vec![8], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![8], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RY, vec![5], vec![], vec![4.548879]),
//         HirCircuit::hir_rep(GateKind::CX, vec![11], vec![4], vec![]),
//         HirCircuit::hir_rep(GateKind::Z, vec![4], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![7], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![19], vec![], vec![3.582320]),
//         HirCircuit::hir_rep(GateKind::CX, vec![4], vec![2], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![2], vec![4], vec![]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![14], vec![], vec![4.892729]),
//         HirCircuit::hir_rep(GateKind::Z, vec![12], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RY, vec![15], vec![], vec![5.251351]),
//         HirCircuit::hir_rep(GateKind::RX, vec![11], vec![], vec![5.119766]),
//         HirCircuit::hir_rep(GateKind::RY, vec![5], vec![], vec![4.926349]),
//         HirCircuit::hir_rep(GateKind::CX, vec![3], vec![0], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![0], vec![], vec![4.002023]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![8], vec![1], vec![]),
//         HirCircuit::hir_rep(GateKind::Z, vec![5], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![16], vec![15], vec![]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![16], vec![], vec![5.095320]),
//         HirCircuit::hir_rep(GateKind::Y, vec![17], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![12], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![10], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::X, vec![10], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![3], vec![], vec![0.287504]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![16], vec![], vec![3.804293]),
//         HirCircuit::hir_rep(GateKind::T, vec![3], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![19], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Y, vec![9], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![18], vec![11], vec![]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![11], vec![], vec![2.116584]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![9], vec![19], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![11], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![10], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![13], vec![15], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![3], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![0], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![2], vec![], vec![2.110393]),
//         HirCircuit::hir_rep(GateKind::RX, vec![9], vec![], vec![2.307360]),
//         HirCircuit::hir_rep(GateKind::T, vec![10], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![11], vec![], vec![1.357375]),
//         HirCircuit::hir_rep(GateKind::Z, vec![2], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![2], vec![], vec![1.381994]),
//         HirCircuit::hir_rep(GateKind::CX, vec![15], vec![10], vec![]),
//         HirCircuit::hir_rep(GateKind::Z, vec![13], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![8], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Z, vec![7], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![14], vec![13], vec![]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![2], vec![], vec![1.716504]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![6], vec![], vec![1.028508]),
//         HirCircuit::hir_rep(GateKind::H, vec![14], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::X, vec![6], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::X, vec![14], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::X, vec![10], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![17], vec![], vec![1.413874]),
//         HirCircuit::hir_rep(GateKind::CX, vec![3], vec![14], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![15], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RY, vec![19], vec![], vec![2.728059]),
//         HirCircuit::hir_rep(GateKind::RY, vec![2], vec![], vec![1.644723]),
//         HirCircuit::hir_rep(GateKind::T, vec![11], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::X, vec![5], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::X, vec![5], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![6], vec![], vec![1.551178]),
//         HirCircuit::hir_rep(GateKind::CX, vec![13], vec![10], vec![]),
//         HirCircuit::hir_rep(GateKind::Y, vec![18], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![3], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![18], vec![], vec![1.342467]),
//         HirCircuit::hir_rep(GateKind::Z, vec![19], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![18], vec![11], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![4], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Y, vec![14], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Z, vec![4], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RY, vec![3], vec![], vec![4.170940]),
//         HirCircuit::hir_rep(GateKind::S, vec![14], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![18], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![1], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![14], vec![], vec![]),
//     ]
// }

// fn after_rayon_implementation_circuit() -> Vec<HirOp> {
//     vec![
//         HirCircuit::hir_rep(GateKind::H, vec![0], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::X, vec![3], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RY, vec![1], vec![], vec![0.37]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![7], vec![], vec![1.21]),
//         HirCircuit::hir_rep(GateKind::T, vec![12], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![5], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Y, vec![9], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![15], vec![], vec![0.83]),
//         HirCircuit::hir_rep(GateKind::Z, vec![18], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![1], vec![0], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![5], vec![2], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![9], vec![7], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![12], vec![10], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![15], vec![14], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![2], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![4], vec![], vec![1.17]),
//         HirCircuit::hir_rep(GateKind::RY, vec![6], vec![], vec![0.52]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![8], vec![], vec![2.31]),
//         HirCircuit::hir_rep(GateKind::X, vec![11], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Y, vec![13], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![16], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![19], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![4], vec![1], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![8], vec![5], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![11], vec![9], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![16], vec![12], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![18], vec![15], vec![]),
//         HirCircuit::hir_rep(GateKind::RY, vec![3], vec![], vec![0.91]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![6], vec![], vec![1.73]),
//         HirCircuit::hir_rep(GateKind::RX, vec![10], vec![], vec![0.44]),
//         HirCircuit::hir_rep(GateKind::H, vec![14], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::X, vec![17], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Z, vec![19], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![7], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![2], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![6], vec![0], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![9], vec![3], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![13], vec![8], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![17], vec![11], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![19], vec![14], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![1], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Y, vec![4], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![7], vec![], vec![1.52]),
//         HirCircuit::hir_rep(GateKind::RY, vec![12], vec![], vec![0.68]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![16], vec![], vec![2.14]),
//         HirCircuit::hir_rep(GateKind::X, vec![18], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![9], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![5], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![7], vec![2], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![10], vec![4], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![12], vec![6], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![15], vec![13], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![19], vec![17], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![0], vec![], vec![0.73]),
//         HirCircuit::hir_rep(GateKind::RY, vec![5], vec![], vec![1.34]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![8], vec![], vec![0.97]),
//         HirCircuit::hir_rep(GateKind::H, vec![10], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::X, vec![13], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Y, vec![16], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Z, vec![18], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![3], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![8], vec![1], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![14], vec![5], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![16], vec![9], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![18], vec![11], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![19], vec![12], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![0], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::T, vec![4], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![6], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![9], vec![], vec![2.01]),
//         HirCircuit::hir_rep(GateKind::RY, vec![11], vec![], vec![0.39]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![15], vec![], vec![1.88]),
//         HirCircuit::hir_rep(GateKind::X, vec![17], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Y, vec![19], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![6], vec![3], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![11], vec![7], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![15], vec![10], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![18], vec![13], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![16], vec![14], vec![]),
//         HirCircuit::hir_rep(GateKind::RY, vec![2], vec![], vec![0.82]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![5], vec![], vec![1.46]),
//         HirCircuit::hir_rep(GateKind::RX, vec![8], vec![], vec![0.61]),
//         HirCircuit::hir_rep(GateKind::H, vec![12], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::X, vec![15], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::Z, vec![17], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![19], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![5], vec![0], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![10], vec![2], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![14], vec![6], vec![]),
//         HirCircuit::hir_rep(GateKind::CZ, vec![17], vec![9], vec![]),
//         HirCircuit::hir_rep(GateKind::CX, vec![19], vec![11], vec![]),
//         HirCircuit::hir_rep(GateKind::H, vec![3], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::RX, vec![7], vec![], vec![1.11]),
//         HirCircuit::hir_rep(GateKind::RY, vec![10], vec![], vec![0.56]),
//         HirCircuit::hir_rep(GateKind::RZ, vec![13], vec![], vec![2.27]),
//         HirCircuit::hir_rep(GateKind::T, vec![16], vec![], vec![]),
//         HirCircuit::hir_rep(GateKind::S, vec![18], vec![], vec![]),
//     ]
// }

// fn summarize(times: &[f64]) -> Stats {
//     let avg = times.iter().sum::<f64>() / times.len() as f64;
//     let min = times.iter().copied().fold(f64::INFINITY, f64::min);
//     let max = times.iter().copied().fold(f64::NEG_INFINITY, f64::max);
//     let variance = times
//         .iter()
//         .map(|time| {
//             let diff = time - avg;
//             diff * diff
//         })
//         .sum::<f64>()
//         / times.len() as f64;

//     Stats {
//         avg,
//         min,
//         max,
//         std_dev: variance.sqrt(),
//     }
// }

// fn export_benchmark_sc_csv(times: &[f64], filename: &str) -> std::io::Result<()> {
//     use std::fs::File;
//     use std::io::Write;

//     let mut file = File::create(filename)?;
//     writeln!(file, "run,time_ms,avg_ms,min_ms,max_ms,std_dev")?;

//     let mut running = Vec::new();
//     for (i, &t) in times.iter().enumerate() {
//         running.push(t);
//         let s = summarize(&running);
//         writeln!(
//             file,
//             "{},{:.3},{:.3},{:.3},{:.3},{:.3}",
//             i + 1,
//             t,
//             s.avg,
//             s.min,
//             s.max,
//             s.std_dev
//         )?;
//     }
//     Ok(())
// }

// fn benchmark_statevector_collect(n: usize, circuit: &[HirOp], runs: usize) -> (Stats, Vec<f64>) {
//     let optimized = passmanager(clone_circuit(circuit), n);
//     let mut times = Vec::with_capacity(runs);

//     for _ in 0..runs {
//         let state = StateVector::from_basis_states(n, vec![0]);
//         let size = state.amplitude.len();
//         let mut backend = Backend {
//             state,
//             scratch: vec![Complex::new(0.0, 0.0); size],
//         };
//         let executable = clone_circuit(&optimized);
//         let start = Instant::now();
//         execute(executable, &mut backend);
//         times.push(start.elapsed().as_secs_f64() * 1000.0);
//     }

//     let stats = summarize(&times);
//     (stats, times)
// }

// fn benchmark_statevector(n: usize, circuit: &[HirOp], runs: usize) -> Stats {
//     let (stats, times) = benchmark_statevector_collect(n, circuit, runs);
//     if n == 20 {
//         let _ = export_benchmark_sc_csv(&times, "benchmark_sc.csv");
//     }
//     stats
// }



// fn print_rows(title: &str, rows: &[Row]) {
//     println!("\n{}", title);
//     println!("| Qubits | Gates | Avg (ms) | Min (ms) | Max (ms) | Std Dev | Note |");
//     println!("|-------:|------:|---------:|---------:|---------:|--------:|------|");
//     for row in rows {
//         match row.stats {
//             Some(stats) => println!(
//                 "| {} | {} | {:.3} | {:.3} | {:.3} | {:.3} | {} |",
//                 row.qubits,
//                 row.gates,
//                 stats.avg,
//                 stats.min,
//                 stats.max,
//                 stats.std_dev,
//                 row.note.as_deref().unwrap_or("")
//             ),
//             None => println!(
//                 "| {} | {} | N/A | N/A | N/A | N/A | {} |",
//                 row.qubits,
//                 row.gates,
//                 row.note.as_deref().unwrap_or("")
//             ),
//         }
//     }
// }

// fn env_usize(name: &str, default: usize) -> usize {
//     env::var(name)
//         .ok()
//         .and_then(|value| value.parse::<usize>().ok())
//         .unwrap_or(default)
// }

// fn gate_name(gate: GateKind) -> &'static str {
//     match gate {
//         GateKind::H => "H",
//         GateKind::X => "X",
//         GateKind::Y => "Y",
//         GateKind::Z => "Z",
//         GateKind::S => "S",
//         GateKind::T => "T",
//         GateKind::RX => "RX",
//         GateKind::RY => "RY",
//         GateKind::RZ => "RZ",
//         GateKind::CX => "CX",
//         GateKind::CZ => "CZ",
//         GateKind::SWAP => "SWAP",
//         GateKind::CSWAP => "CSWAP",
//         GateKind::I => "I",
//     }
// }

// fn print_circuits(circuits: &[(usize, Vec<HirOp>)]) {
//     println!("qubits,index,gate,targets,controls,params");
//     for (qubits, circuit) in circuits {
//         for (index, op) in circuit.iter().enumerate() {
//             if let HirOp::Gate(gate) = op {
//                 let targets = gate
//                     .targets
//                     .iter()
//                     .map(|target| target.to_string())
//                     .collect::<Vec<_>>()
//                     .join(";");
//                 let controls = gate
//                     .controls
//                     .iter()
//                     .map(|control| control.to_string())
//                     .collect::<Vec<_>>()
//                     .join(";");
//                 let params = gate
//                     .params
//                     .iter()
//                     .map(|param| format!("{param:.17}"))
//                     .collect::<Vec<_>>()
//                     .join(";");
//                 println!(
//                     "{},{},{},{},{},{}",
//                     qubits,
//                     index,
//                     gate_name(gate.kind),
//                     targets,
//                     controls,
//                     params
//                 );
//             }
//         }
//     }
// }

// fn main() {
//     let runs = env_usize("REPORT_RUNS", DEFAULT_RUNS);
//     let max_dm_qubits = env_usize("REPORT_MAX_DM_QUBITS", DEFAULT_MAX_DM_QUBITS);
//     let circuits: Vec<(usize, Vec<HirOp>)> = QUBITS
//         .iter()
//         .map(|&qubits| (qubits, random_circuit(qubits)))
//         .collect();
//     let fair_game = fair_game_circuit();
//     let final_fair_game = final_fair_game_circuit();
//     let after_rayon = after_rayon_implementation_circuit();

//     if env::var("REPORT_AFTER_RAYON_ONLY").is_ok() {
//         let stats = benchmark_statevector(20, &after_rayon, runs);
//         print_rows(
//             "AFTER RAYON IMPLEMENTATION PROFILING - STATEVECTOR",
//             &[Row {
//                 qubits: 20,
//                 gates: after_rayon.len(),
//                 stats: Some(stats),
//                 note: Some("Exact user-provided gate sequence from 2026-08-12; list contains 97 operations as written".to_string()),
//             }],
//         );
//         return;
//     }

//     if env::var("REPORT_FINAL_FAIR_GAME_ONLY").is_ok() {
//         let stats = benchmark_statevector(20, &final_fair_game, runs);
//         print_rows(
//             "final Fair_Game - STATEVECTOR",
//             &[Row {
//                 qubits: 20,
//                 gates: final_fair_game.len(),
//                 stats: Some(stats),
//                 note: Some("Final 100-gate sequence provided on 2026-08-08".to_string()),
//             }],
//         );
//         return;
//     }

//     if env::var("REPORT_FAIR_GAME_ONLY").is_ok() {
//         let stats = benchmark_statevector(20, &fair_game, runs);
//         print_rows(
//             "FAIR_GAME 3.0 - STATEVECTOR",
//             &[Row {
//                 qubits: 20,
//                 gates: fair_game.len(),
//                 stats: Some(stats),
//                 note: Some("Same exact sequence after explicit scratch clear path in every gate implementation".to_string()),
//             }],
//         );
//         return;
//     }

//     if env::var("REPORT_PRINT_CIRCUITS").is_ok() {
//         print_circuits(&circuits);
//         return;
//     }

//     println!("Quantum simulator execute-only benchmark");
//     println!("Seed: {SEED}");
//     println!("Runs per measured row: {runs}");
//     println!("Gates per circuit: {GATE_COUNT}");
//     println!("Gate set: H, X, Y, Z, S, T, RX, RY, RZ, CX, CZ");
//     println!("SWAP and CSWAP are intentionally excluded.");
//     println!("Fair-game sequence includes SWAP and CSWAP.");

//     let mut statevector_rows = Vec::new();
//     for (qubits, circuit) in &circuits {
//         println!("Running StateVector: {qubits} qubits");
//         statevector_rows.push(Row {
//             qubits: *qubits,
//             gates: GATE_COUNT,
//             stats: Some(benchmark_statevector(*qubits, circuit, runs)),
//             note: None,
//         });
//     }

//     let mut density_rows = Vec::new();
//     for (qubits, circuit) in &circuits {
//         if *qubits > max_dm_qubits {
//             density_rows.push(Row {
//                 qubits: *qubits,
//                 gates: GATE_COUNT,
//                 stats: None,
//                 note: Some(format!(
//                     "Skipped; set REPORT_MAX_DM_QUBITS={} to attempt this memory-heavy row",
//                     qubits
//                 )),
//             });
//             continue;
//         }

//         println!("Running Density Matrix: {qubits} qubits");
//         density_rows.push(Row {
//             qubits: *qubits,
//             gates: GATE_COUNT,
//             stats: Some(benchmark_density_matrix(*qubits, circuit, runs)),
//             note: None,
//         });
//     }

//     print_rows("STATEVECTOR", &statevector_rows);
//     print_rows("DENSITY MATRIX", &density_rows);
//     let fair_game_stats = benchmark_statevector(20, &fair_game, runs);
//     print_rows(
//         "FAIR_GAME 3.0 - STATEVECTOR",
//         &[Row {
//             qubits: 20,
//             gates: fair_game.len(),
//             stats: Some(fair_game_stats),
//             note: Some("Same exact sequence after explicit scratch clear path in every gate implementation".to_string()),
//         }],
//     );
//     let final_fair_game_stats = benchmark_statevector(20, &final_fair_game, runs);
//     print_rows(
//         "final Fair_Game - STATEVECTOR",
//         &[Row {
//             qubits: 20,
//             gates: final_fair_game.len(),
//             stats: Some(final_fair_game_stats),
//             note: Some("Final 100-gate sequence provided on 2026-08-08".to_string()),
//         }],
//     );
// }
fn main(){
    println!("Hello");
}