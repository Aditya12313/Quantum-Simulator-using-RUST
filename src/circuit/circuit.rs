use crate::execution::execution::execute;
use crate::state_vector::statevector::*;
use crate::ir::hir::*;
use crate::pass_manager::passmanager::passmanager;
use crate::backend::backend::Backend;
use std::io;
use num_complex::Complex;
use crate::density_matrix::density_matrix::*;
use crate::measurement::measurement_sv::measure_all_sv;
use crate::measurement::measurement_dm::measure_all_dm;

pub fn read_u32(prompt: &str) -> usize {
    let mut input = String::new();

    println!("{}", prompt);

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().parse().expect("Invalid number")
}

pub fn read_f64(prompt: &str) -> f64 {
    let mut input = String::new();

    println!("{}", prompt);

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().parse().expect("Invalid number")
}
pub fn index_to_bin(index: usize, num_qubits: usize) -> String {
    format!("{:0width$b}", index, width = num_qubits)
}
pub fn circuit_builder() {
    let mut input = String::new();
    println!("Enter number of qubits:");
    io::stdin().read_line(&mut input).expect("Failed to read");
     let n: usize = input.trim().parse().unwrap_or(0);
    input.clear();

    println!("Enter the number of basis states:");
   
    io::stdin().read_line(&mut input).unwrap();
    let k: usize = input.trim().parse().unwrap_or(0);
    input.clear();
    let mut states = Vec::new();

    for i in 0..k {
        input.clear();
        println!("Enter basis state {}:", (i+1));
        io::stdin().read_line(&mut input).unwrap();
        let bin = input.trim();
        let idx = StateVector::bin_to_int(bin);
        states.push(idx);
    }
    input.clear();
        println!("Enter the choice:(1,2)");
        println!("1) Measure the state_vector");
        println!("2) Density matrix implementation");
        io::stdin().read_line(&mut input).unwrap();
        let option:usize=input.trim().parse().unwrap(); 
     let  statevector=StateVector::from_basis_states(n, states);

    let mut circuit: Vec<HirOp> = Vec::new();
    loop {
    let mut input = String::new();

println!("Enter gate (or B to quit):");
io::stdin().read_line(&mut input).unwrap();

let input = input.trim();

if input.eq_ignore_ascii_case("B") {
    break;
}

let gate = match GateKind::from_token(input) {
    Some(g) => g,
    None => {
        println!("Unknown gate");
        continue;
    }
};
        match gate {
    GateKind::H | GateKind::X | GateKind::Y | GateKind::Z | GateKind::S| GateKind::T => {
        let target:Vec<usize> = vec![read_u32("Enter target qubit:")];

        let op = HirCircuit::hir_rep(
            gate,
            target,
            vec![],
            vec![],
        );

        circuit.push(op);
    }

    GateKind::CX | GateKind::CZ => {
        let target = vec![read_u32("Enter target qubit:")];
        let control = vec![read_u32("Enter control qubit:")];

        let op = HirCircuit::hir_rep(
            gate,
            target,
            control,
            vec![],
        );

        circuit.push(op);
    }

    GateKind::RX | GateKind::RY | GateKind::RZ => {
        let target = vec![read_u32("Enter target qubit:")];
        let theta = read_f64("Enter theta (radians):");

        let op = HirCircuit::hir_rep(
            gate,
            target,
            vec![],
            vec![theta],
        );

        circuit.push(op);
    }
    GateKind::CSWAP=>{
        let mut target = vec![read_u32("Enter target qubit1:")];
        target.push(read_u32("Enter target qubit2:"));
        let control = vec![read_u32("Enter control qubit:")];

        let op = HirCircuit::hir_rep(
            gate,
            target,
            control,
            vec![],
        );

        circuit.push(op);
    }
    GateKind::SWAP=>{
        let mut target = vec![read_u32("Enter target qubit1:")];
        target.push(read_u32("Enter target qubit2:"));

        let op = HirCircuit::hir_rep(
            gate,
            target,
            vec![],
            vec![],
        );

        circuit.push(op);
    }
    GateKind::I=>{}
}
        
    }
   
  println!("\nHIR Circuit:");

for (i, op) in circuit.iter().enumerate() {
    println!("{}: {:?}", i, op);
}
       circuit= passmanager(circuit,n);
      let size = 1 << n;

        let mut backend = Backend {
            state: statevector,
            scratch: vec![Complex::new(0.0,0.0); size],
             classical: vec![],
        };
    execute(circuit, &mut backend);
       println!("\nFinal state:");
   for (i, amp) in backend.get_state().amplitude.iter().enumerate() {
    println!("|{:0width$b}> : {:.6}", i, amp, width=n);
    }
    
        if option==1 {measure_all_sv(backend.get_state());}
        if option==2 {
            let sv=backend.get_state();
            let dm=DensityMatrix::pure_state(&sv);
            
            let mut circuit: Vec<HirOp> = Vec::new();
           loop {
                let mut input = String::new();

            println!("Enter the operation (or B to quit):");
        io::stdin().read_line(&mut input).unwrap();

        let input = input.trim();

        if input.eq_ignore_ascii_case("B") {
            break;
        }

        let gate = match GateKind::from_token(input) {
            Some(g) => g,
            None => {
                println!("Unknown gate");
                continue;
            }
        };
                match gate {
            GateKind::H | GateKind::X | GateKind::Y | GateKind::Z | GateKind::S| GateKind::T => {
                let target:Vec<usize> = vec![read_u32("Enter target qubit:")];

                let op = HirCircuit::hir_rep(
                    gate,
                    target,
                    vec![],
                    vec![],
                );

                circuit.push(op);
            }

            GateKind::CX | GateKind::CZ => {
                let target = vec![read_u32("Enter target qubit:")];
                let control = vec![read_u32("Enter control qubit:")];

                let op = HirCircuit::hir_rep(
                    gate,
                    target,
                    control,
                    vec![],
                );

                circuit.push(op);
            }

            GateKind::RX | GateKind::RY | GateKind::RZ => {
                let target = vec![read_u32("Enter target qubit:")];
                let theta = read_f64("Enter theta (radians):");

                let op = HirCircuit::hir_rep(
                    gate,
                    target,
                    vec![],
                    vec![theta],
                );

                circuit.push(op);
            }
            GateKind::CSWAP=>{
                let mut target = vec![read_u32("Enter target qubit1:")];
                target.push(read_u32("Enter target qubit2:"));
                let control = vec![read_u32("Enter control qubit:")];

                let op = HirCircuit::hir_rep(
                    gate,
                    target,
                    control,
                    vec![],
                );

                circuit.push(op);
            }
            GateKind::SWAP=>{
                let mut target = vec![read_u32("Enter target qubit1:")];
                target.push(read_u32("Enter target qubit2:"));

                let op = HirCircuit::hir_rep(
                    gate,
                    target,
                    vec![],
                    vec![],
                );

                circuit.push(op);
            }
            GateKind::I=>{}
        }
                
    }
             let size = dm.data.len();
                let mut backend = Backend {state: dm,  scratch: vec![Complex::new(0.0,0.0); size], classical: vec![],};
                circuit= passmanager(circuit,n);
               

                execute(circuit, &mut backend);

               
            
            println!("Enter the qubit to be traced out (-1 to skip):");
            input.clear();
            io::stdin().read_line(&mut input).unwrap();

            let x: isize = input.trim().parse().unwrap();

            if x != -1 {
                let new_dm = DensityMatrix::partial_trace(backend.get_state(), x as usize, n);
                DensityMatrix::print_dm(&new_dm);
                measure_all_dm(&new_dm)
            } else {
                DensityMatrix::print_dm(backend.get_state());
                measure_all_dm(backend.get_state())
            }
        }

}
