use std::io;
use quantum_sim::circuit::circuit::circuit_builder;
use quantum_sim::Algorithms::teleportation::teleportation;

// 🔥 IMPORT GROVER
use quantum_sim::Algorithms::grover::run_grover;

fn main() {
    println!("Enter 0 for manual circuit OR 1 for Grover algorithm OR 2 for teleportation:");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let choice: usize = input.trim().parse().unwrap_or(0);
    input.clear();

    if choice == 1 {
       run_grover();
    }

  else  if choice == 2 {
        
       teleportation();
    }
    else {
        circuit_builder();
    }
}
