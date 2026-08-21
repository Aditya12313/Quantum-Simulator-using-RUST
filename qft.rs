use quantum_sim::state_vector::statevector::StateVector;
use quantum_sim::ir::hir::{GateKind, HirCircuit, HirOp};
use quantum_sim::execution::execution::execute; 
use quantum_sim::backend::backend::Backend; 
use num_complex::Complex; 
use std::f64::consts::PI as pi;
use std::io;
pub fn qft(){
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
    let  sv=StateVector::from_basis_states(n, states);

    let n=sv.n;
    let size=1<<n;
    let mut circuit: Vec<HirOp>=vec![HirCircuit::hir_rep(GateKind::H, vec![0], vec![], vec![])];
    for i in 0..n{
        if i!=0{
            circuit.push(HirCircuit::hir_rep(GateKind::H, vec![i], vec![], vec![]));
        }
        for j in (i+1)..n{
            let k=(j-i)+1;
            let theta = 2.0 * std::f64::consts::PI / 2_f64.powi(k as i32);

            circuit.push(HirCircuit::hir_rep(
                GateKind::RZ,
                vec![i],
                vec![],
                vec![theta / 2.0],
            ));

            circuit.push(HirCircuit::hir_rep(
                GateKind::RZ,
                vec![j],
                vec![],
                vec![theta / 2.0],
            ));

            circuit.push(HirCircuit::hir_rep(
                GateKind::CX,
                vec![j],
                vec![i],
                vec![],
            ));

            circuit.push(HirCircuit::hir_rep(
                GateKind::RZ,
                vec![j],
                vec![],
                vec![-theta / 2.0],
            ));

            circuit.push(HirCircuit::hir_rep(
                GateKind::CX,
                vec![j],
                vec![i],
                vec![],
            ));
                    }
         }

    let mut i = 0;
let mut j = n - 1;

    while i < j {
                circuit.push(HirCircuit::hir_rep(
                    GateKind::SWAP,
                    vec![i, j],
                    vec![],
                    vec![],
                ));

                i += 1;
                j -= 1;
    }
    let mut backend:Backend<StateVector>=Backend{state:sv,scratch:vec![Complex::new(0.0,0.0);size],classical:vec![]};
    execute(circuit,&mut backend);
     for (i, amp) in backend.get_state().amplitude.iter().enumerate() {
    println!("|{:0width$b}> : {:.6}", i, amp, width=n);
    }
}

fn main(){
    qft();
}