// use quantum_sim::backend::backend::Backend;
// use quantum_sim::density_matrix::density_matrix::densitymatrix;
// use quantum_sim::execution::execution::execute;
// use quantum_sim::ir::hir::*;
// use quantum_sim::pass_manager::passmanager::passmanager;

// use num_complex::Complex;
// use std::time::Instant;

// fn main() {
//     // ------------------------------------------------------------
//     // Configuration
//     // ------------------------------------------------------------

//     let n: usize = 12;

//     // ------------------------------------------------------------
//     // Create |000...000><000...000|
//     // ------------------------------------------------------------

//     let dimension = 1usize << n;
//     let matrix_size = dimension * dimension;

//     let mut data = vec![Complex::new(0.0, 0.0); matrix_size];

//     // |0><0|
//     data[0] = Complex::new(1.0, 0.0);

//     let dm = densitymatrix {
//         n,
//         data,
//     };

//     // ------------------------------------------------------------
//     // Build 100-gate circuit
//     // ------------------------------------------------------------

//     let mut circuit: Vec<HirOp> = Vec::with_capacity(100);

//     // 100 deterministic gates over 12 qubits.
//     //
//     // The circuit deliberately contains a mixture of:
//     // H, X, Y, Z,
//     // S, T,
//     // RX, RY, RZ,
//     // CX, CZ.
//     //
//     // This gives the density-matrix implementation
//     // a reasonably representative workload.

//     let gates = vec![
//         // 1 - 10
//         HirCircuit::HirRep(GateKind::H, vec![0], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::X, vec![1], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RY, vec![2], vec![], vec![0.37]),
//         HirCircuit::HirRep(GateKind::CX, vec![3], vec![0], vec![]),
//         HirCircuit::HirRep(GateKind::Z, vec![4], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RX, vec![5], vec![], vec![0.81]),
//         HirCircuit::HirRep(GateKind::CZ, vec![6], vec![2], vec![]),
//         HirCircuit::HirRep(GateKind::S, vec![7], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::T, vec![8], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RZ, vec![9], vec![], vec![1.13]),

//         // 11 - 20
//         HirCircuit::HirRep(GateKind::H, vec![10], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::X, vec![11], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::CX, vec![2], vec![1], vec![]),
//         HirCircuit::HirRep(GateKind::RY, vec![4], vec![], vec![0.52]),
//         HirCircuit::HirRep(GateKind::Z, vec![6], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RX, vec![8], vec![], vec![0.91]),
//         HirCircuit::HirRep(GateKind::CZ, vec![10], vec![5], vec![]),
//         HirCircuit::HirRep(GateKind::S, vec![3], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::T, vec![5], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RZ, vec![7], vec![], vec![0.66]),

//         // 21 - 30
//         HirCircuit::HirRep(GateKind::H, vec![1], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::Y, vec![3], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::CX, vec![5], vec![2], vec![]),
//         HirCircuit::HirRep(GateKind::RY, vec![7], vec![], vec![1.27]),
//         HirCircuit::HirRep(GateKind::Z, vec![9], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RX, vec![11], vec![], vec![0.43]),
//         HirCircuit::HirRep(GateKind::CZ, vec![4], vec![8], vec![]),
//         HirCircuit::HirRep(GateKind::S, vec![6], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::T, vec![10], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RZ, vec![0], vec![], vec![0.94]),

//         // 31 - 40
//         HirCircuit::HirRep(GateKind::H, vec![2], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::X, vec![4], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::CX, vec![6], vec![3], vec![]),
//         HirCircuit::HirRep(GateKind::RY, vec![8], vec![], vec![0.73]),
//         HirCircuit::HirRep(GateKind::Z, vec![10], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RX, vec![1], vec![], vec![1.41]),
//         HirCircuit::HirRep(GateKind::CZ, vec![7], vec![9], vec![]),
//         HirCircuit::HirRep(GateKind::S, vec![11], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::T, vec![3], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RZ, vec![5], vec![], vec![0.38]),

//         // 41 - 50
//         HirCircuit::HirRep(GateKind::H, vec![6], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::Y, vec![8], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::CX, vec![10], vec![4], vec![]),
//         HirCircuit::HirRep(GateKind::RY, vec![0], vec![], vec![0.59]),
//         HirCircuit::HirRep(GateKind::Z, vec![2], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RX, vec![9], vec![], vec![1.07]),
//         HirCircuit::HirRep(GateKind::CZ, vec![11], vec![6], vec![]),
//         HirCircuit::HirRep(GateKind::S, vec![1], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::T, vec![4], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RZ, vec![8], vec![], vec![0.82]),

//         // 51 - 60
//         HirCircuit::HirRep(GateKind::H, vec![3], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::X, vec![7], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::CX, vec![9], vec![5], vec![]),
//         HirCircuit::HirRep(GateKind::RY, vec![11], vec![], vec![1.19]),
//         HirCircuit::HirRep(GateKind::Z, vec![1], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RX, vec![4], vec![], vec![0.47]),
//         HirCircuit::HirRep(GateKind::CZ, vec![2], vec![10], vec![]),
//         HirCircuit::HirRep(GateKind::S, vec![6], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::T, vec![9], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RZ, vec![0], vec![], vec![1.31]),

//         // 61 - 70
//         HirCircuit::HirRep(GateKind::H, vec![5], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::Y, vec![10], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::CX, vec![8], vec![1], vec![]),
//         HirCircuit::HirRep(GateKind::RY, vec![3], vec![], vec![0.91]),
//         HirCircuit::HirRep(GateKind::Z, vec![7], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RX, vec![2], vec![], vec![0.62]),
//         HirCircuit::HirRep(GateKind::CZ, vec![5], vec![11], vec![]),
//         HirCircuit::HirRep(GateKind::S, vec![0], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::T, vec![8], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RZ, vec![6], vec![], vec![0.57]),

//         // 71 - 80
//         HirCircuit::HirRep(GateKind::H, vec![9], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::X, vec![2], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::CX, vec![4], vec![7], vec![]),
//         HirCircuit::HirRep(GateKind::RY, vec![6], vec![], vec![1.02]),
//         HirCircuit::HirRep(GateKind::Z, vec![11], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RX, vec![0], vec![], vec![0.74]),
//         HirCircuit::HirRep(GateKind::CZ, vec![9], vec![3], vec![]),
//         HirCircuit::HirRep(GateKind::S, vec![5], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::T, vec![7], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RZ, vec![10], vec![], vec![1.22]),

//         // 81 - 90
//         HirCircuit::HirRep(GateKind::H, vec![11], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::Y, vec![1], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::CX, vec![3], vec![8], vec![]),
//         HirCircuit::HirRep(GateKind::RY, vec![5], vec![], vec![0.68]),
//         HirCircuit::HirRep(GateKind::Z, vec![9], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RX, vec![7], vec![], vec![1.16]),
//         HirCircuit::HirRep(GateKind::CZ, vec![0], vec![4], vec![]),
//         HirCircuit::HirRep(GateKind::S, vec![10], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::T, vec![2], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RZ, vec![8], vec![], vec![0.49]),

//         // 91 - 100
//         HirCircuit::HirRep(GateKind::H, vec![4], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::X, vec![6], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::CX, vec![11], vec![0], vec![]),
//         HirCircuit::HirRep(GateKind::RY, vec![2], vec![], vec![0.87]),
//         HirCircuit::HirRep(GateKind::Z, vec![8], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RX, vec![5], vec![], vec![1.33]),
//         HirCircuit::HirRep(GateKind::CZ, vec![10], vec![7], vec![]),
//         HirCircuit::HirRep(GateKind::S, vec![3], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::T, vec![9], vec![], vec![]),
//         HirCircuit::HirRep(GateKind::RZ, vec![1], vec![], vec![0.71]),
//     ];

//     circuit.extend(gates);

//     assert_eq!(
//         circuit.len(),
//         100,
//         "Benchmark must contain exactly 100 gates"
//     );

//     println!("==============================================");
//     println!("Rust Quantum Simulator - Density Matrix");
//     println!("==============================================");
//     println!("Qubits       : {}", n);
//     println!("Dimension    : {}", dimension);
//     println!("Matrix size  : {} x {}", dimension, dimension);
//     println!("Gates        : {}", circuit.len());
//     println!(
//         "Memory       : {:.2} MB",
//         (matrix_size * std::mem::size_of::<Complex<f64>>()) as f64
//             / (1024.0 * 1024.0)
//     );
//     println!("==============================================");

//     // ------------------------------------------------------------
//     // Pass through your optimization layer
//     // ------------------------------------------------------------

//     let optimized_circuit = passmanager(circuit, n);

//     println!(
//         "Optimized gates: {}",
//         optimized_circuit.len()
//     );

//     // ------------------------------------------------------------
//     // Backend
//     // ------------------------------------------------------------

//     let scratch_size = matrix_size;

//     let mut backend = Backend {
//         state: dm,
//         scratch: vec![Complex::new(0.0, 0.0); scratch_size],
//     };

//     // ------------------------------------------------------------
//     // Warm-up
//     // ------------------------------------------------------------

//     println!("\nWarming up...");

//     execute(
//         optimized_circuit.clone(),
//         &mut backend,
//     );

//     // ------------------------------------------------------------
//     // Benchmark
//     // ------------------------------------------------------------

//     let iterations = 5;

//     println!(
//         "\nRunning {} benchmark iterations...",
//         iterations
//     );

//     let mut total = 0.0;

//     for i in 0..iterations {
//         // Reset the density matrix to |0><0|
//         backend.state.data.fill(Complex::new(0.0, 0.0));
//         backend.state.data[0] = Complex::new(1.0, 0.0);

//         let start = Instant::now();

//         execute(
//             optimized_circuit.clone(),
//             &mut backend,
//         );

//         let elapsed = start.elapsed();

//         let seconds = elapsed.as_secs_f64();
//         total += seconds;

//         println!(
//             "Run {:2}: {:.6} seconds",
//             i + 1,
//             seconds
//         );
//     }

//     // ------------------------------------------------------------
//     // Results
//     // ------------------------------------------------------------

//     let average = total / iterations as f64;

//     println!("\n==============================================");
//     println!("Benchmark Result");
//     println!("==============================================");
//     println!("Average time : {:.6} seconds", average);
//     println!("Average time : {:.3} ms", average * 1000.0);
//     println!("Gates        : 100");
//     println!("Qubits       : 12");
//     println!("==============================================");
// }