use crate::backend::backend::Backend;
use crate::backends::ascii::emit_ascii;
use crate::density_matrix::density_matrix::*;
use crate::execution::execution::execute;
use crate::frontend::lower::lower_hir_to_ir;
use crate::frontend::opt::optimize_ir;
use crate::ir::hir::*;
use crate::measurement::measurement_sv::*;
use crate::pass_manager::passmanager::passmanager;
use crate::representation::index_to_bin;
use crate::state_vector::statevector::*;
use num_complex::Complex;
use std::io::{self, Write};

pub fn read_u32(prompt: &str) -> usize {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    input.trim().parse().expect("Invalid number")
}

pub fn read_f64(prompt: &str) -> f64 {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    input.trim().parse().expect("Invalid number")
}

pub fn circuit_builder() {
    println!("=== Interactive Quantum Circuit Builder ===");
    println!();

    print!("Enter number of qubits: ");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read");
    let n: usize = input.trim().parse().unwrap_or(2);
    input.clear();

    println!("\nInitial state preparation:");
    println!("1) Start in ground state |0...0>");
    println!("2) Initialize arbitrary superposition of basis states");
    print!("Enter choice (default 1): ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut input).unwrap();
    let init_choice: usize = input.trim().parse().unwrap_or(1);
    input.clear();

    let statevector = if init_choice == 2 {
        print!("Enter number of basis states: ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input).unwrap();
        let k: usize = input.trim().parse().unwrap_or(0);
        input.clear();
        let mut states = Vec::new();

        for i in 0..k {
            print!("Enter basis state {} (binary, e.g. 01): ", i + 1);
            io::stdout().flush().unwrap();
            input.clear();
            io::stdin().read_line(&mut input).unwrap();
            let bin = input.trim();
            let idx = StateVector::bin_to_int(bin);
            states.push(idx);
        }
        StateVector::from_basis_states(n, states)
    } else {
        StateVector::new_zero(n)
    };

    println!("\nSelect Simulation Engine:");
    println!("1) Statevector Simulation & Measurement Sampling");
    println!("2) Density Matrix Simulation & Partial Trace");
    print!("Enter choice (default 1): ");
    io::stdout().flush().unwrap();
    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let sim_option: usize = input.trim().parse().unwrap_or(1);

    let mut circuit: Vec<HirOp> = Vec::new();
    println!("\nAdd gates to the circuit (available: H, X, Y, Z, S, T, CX, CCX, CZ, SWAP, CSWAP, RX, RY, RZ).");
    println!("Enter 'D' or 'DONE' to finish adding gates.\n");

    loop {
        input.clear();
        print!("Enter gate (or D to finish): ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input).unwrap();

        let input_str = input.trim();
        if input_str.eq_ignore_ascii_case("D")
            || input_str.eq_ignore_ascii_case("DONE")
            || input_str.eq_ignore_ascii_case("B")
            || input_str.eq_ignore_ascii_case("QUIT")
        {
            break;
        }

        let gate = match GateKind::from_token(input_str) {
            Some(g) => g,
            None => {
                println!("Unknown gate: '{}'. Please try again.", input_str);
                continue;
            }
        };

        match gate {
            GateKind::H
            | GateKind::X
            | GateKind::Y
            | GateKind::Z
            | GateKind::S
            | GateKind::T => {
                let target = vec![read_u32("Enter target qubit: ")];
                if target[0] >= n {
                    println!("Error: Target qubit {} exceeds num_qubits {}", target[0], n);
                    continue;
                }
                circuit.push(HirCircuit::hir_rep(gate, target, vec![], vec![]));
            }
             GateKind::CZ => {
                let control = vec![read_u32("Enter control qubit: ")];
                let target = vec![read_u32("Enter target qubit: ")];
                if control[0] >= n || target[0] >= n || control[0] == target[0] {
                    println!("Error: Invalid control/target indices.");
                    continue;
                }
                circuit.push(HirCircuit::hir_rep(gate, target, control, vec![]));
            }
            GateKind::CX => {
               // let n = circuit.num_qubits as usize;

                let num_controls = read_u32("Enter number of control qubits: ");

                let mut control: Vec<usize> = Vec::new();

                for i in 0..num_controls {
                    let q = read_u32(&format!("Enter control qubit {}: ", i + 1));
                    control.push(q as usize);
                }

                let target = vec![read_u32("Enter target qubit: ") as usize];

                // Validate target
                if target[0] >= n {
                    println!("Error: Invalid target qubit index.");
                    continue;
                }

                // Validate controls
                if control.iter().any(|&q| q >= n) {
                    println!("Error: Invalid control qubit index.");
                    continue;
                }

                // Target cannot also be a control
                if control.contains(&target[0]) {
                    println!("Error: Target qubit cannot also be a control qubit.");
                    continue;
                }

                // Controls must be unique
                let mut unique_controls = control.clone();
                unique_controls.sort_unstable();
                unique_controls.dedup();

                if unique_controls.len() != control.len() {
                    println!("Error: Control qubits must be unique.");
                    continue;
                }

                circuit.push(HirCircuit::hir_rep(
                    gate,
                    target,
                    control,
                    vec![],
                ));
            }
            GateKind::SWAP => {
                let t0 = read_u32("Enter target qubit 1: ");
                let t1 = read_u32("Enter target qubit 2: ");
                if t0 >= n || t1 >= n || t0 == t1 {
                    println!("Error: Invalid SWAP qubit indices.");
                    continue;
                }
                circuit.push(HirCircuit::hir_rep(gate, vec![t0, t1], vec![], vec![]));
            }
            GateKind::CSWAP => {
                let control = vec![read_u32("Enter control qubit: ")];
                let t0 = read_u32("Enter target qubit 1: ");
                let t1 = read_u32("Enter target qubit 2: ");
                if control[0] >= n || t0 >= n || t1 >= n || control[0] == t0 || control[0] == t1 || t0 == t1 {
                    println!("Error: Invalid CSWAP control/target indices.");
                    continue;
                }
                circuit.push(HirCircuit::hir_rep(gate, vec![t0, t1], control, vec![]));
            }
            GateKind::RX | GateKind::RY | GateKind::RZ => {
                let target = vec![read_u32("Enter target qubit: ")];
                if target[0] >= n {
                    println!("Error: Target qubit {} exceeds num_qubits {}", target[0], n);
                    continue;
                }
                let theta = read_f64("Enter angle theta (radians): ");
                circuit.push(HirCircuit::hir_rep(gate, target, vec![], vec![theta]));
            }
            GateKind::I => {}
        }
    }

    let hir_circuit = HirCircuit {
        num_qubits: n as u32,
        num_cbits: 0,
        ops: circuit.clone(),
    };
    let ir = lower_hir_to_ir(hir_circuit);

    println!("\n--- Circuit ASCII Visualization ---");
    print!("{}", emit_ascii(&ir));

    println!("\nApplying optimization passes...");
    let opt_ir = optimize_ir(ir);
    println!("Optimized circuit size: {} operations.", opt_ir.ops.len());

    let size = 1 << n;
    if sim_option == 1 {
        let mut backend = Backend {
            state: statevector,
            scratch: vec![Complex::new(0.0, 0.0); size],
            classical:vec![]
        };
        let optimized_ops = passmanager(circuit, n);
        execute(optimized_ops, &mut backend);

        println!("\n=== Final State Amplitudes ===");
        for (i, amp) in backend.get_state().amplitude.iter().enumerate() {
            let prob = amp.norm_sqr();
            if prob > 1e-6 {
                let sign = if amp.im >= 0.0 { "+" } else { "-" };
                println!(
                    "|{}> : {:.6} {} {:.6}i  (Prob: {:.2}%)",
                    index_to_bin(i, n),
                    amp.re,
                    sign,
                    amp.im.abs(),
                    prob * 100.0
                );
            }
        }

        print!("\nRun measurement sampling? (Y/N, default Y): ");
        io::stdout().flush().unwrap();
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        if !input.trim().eq_ignore_ascii_case("N") {
            measure_all_sv(backend.get_state());
        }
    } else {
        let dm = DensityMatrix::pure_state(&statevector);
        let dmsize = dm.data.len();
        let mut backend = Backend {
            state: dm,
            scratch: vec![Complex::new(0.0, 0.0); dmsize],
            classical: vec![]
        };
        let optimized_ops = passmanager(circuit, n);
        execute(optimized_ops, &mut backend);

        println!("\n=== Density Matrix Results ===");
        print!("Enter qubit to trace out (-1 to view full density matrix): ");
        io::stdout().flush().unwrap();
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        let trace_q: isize = input.trim().parse().unwrap_or(-1);

        if trace_q >= 0 && (trace_q as usize) < n {
            let reduced = DensityMatrix::partial_trace(backend.get_state(), trace_q as usize, n);
            println!("\nReduced Density Matrix (qubit q{} traced out):", trace_q);
            DensityMatrix::print_dm(&reduced);
        } else {
            println!("\nFull Density Matrix:");
            DensityMatrix::print_dm(backend.get_state());
        }
    }
}
