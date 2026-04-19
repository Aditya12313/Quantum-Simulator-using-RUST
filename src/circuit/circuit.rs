use std::io;
use crate::gates::CNOT::CNOT::cnotgate;
use crate::gates::CSWAP::CSWAP::cswap_gate;
use crate::gates::H::H::hgate;
use crate::gates::Rx::rx::Rxgate;
use crate::gates::Ry::ry::rygate;
use crate::gates::Rz::rz::Rzgate;
use crate::gates::X::X::xgate;
use crate::gates::Y::Y::ygate;
use crate::gates::Z::Z::zgate;
use crate::measurement::measurement::measure_all;
use crate::state_vector::statevector::StateVector;

pub fn circuit_builder(){
    let mut input=String::new();
    println!("Enter number of qubits:");
        io::stdin().read_line(&mut input).expect("Failed to read");
        let n: usize = input.trim().parse().unwrap_or(0);
        input.clear();

        println!("Enter the number of basis states:");
        io::stdin().read_line(&mut input).expect("Failed to read");

        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        let k: usize = input.trim().parse().unwrap_or(0);

        let mut states = Vec::new();

        for i in 0..k {
            input.clear();
            println!("Enter basis state {}:", i);
            io::stdin().read_line(&mut input).unwrap();
            let bin = input.trim();
            let idx = StateVector::bin_to_int(bin);
            states.push(idx);
        }
        let mut result = StateVector::from_basis_states(n, states);

        loop {
            let mut ans = String::new();
            println!("Enter gate and target (or B to break):");
            io::stdin().read_line(&mut ans).unwrap();
            let ans = ans.trim();

            if ans == "B" {
                break;
            }

            let parts: Vec<&str> = ans.split_whitespace().collect();
            let gate = parts[0];

            if gate == "MCNOT" {
                input.clear();
                println!("Enter number of control qubits:");
                io::stdin().read_line(&mut input).unwrap();
                let qb: usize = input.trim().parse().unwrap_or(0);

                let mut control = Vec::new();
                for i in 0..qb {
                    input.clear();
                    println!("Enter control qubit {}:", i);
                    io::stdin().read_line(&mut input).unwrap();
                    control.push(input.trim().parse().unwrap_or(0));
                }

                input.clear();
                println!("Enter target qubit:");
                io::stdin().read_line(&mut input).unwrap();
                let target: usize = input.trim().parse().unwrap_or(0);

                cnotgate(&mut result, &control, target);
            } else if gate == "CSWAP" {
                println!("Enter control qubit:");
                io::stdin().read_line(&mut input).unwrap();
                let cb: usize = input.trim().parse().unwrap_or(0);

                let mut target = Vec::new();
                for i in 0..2 {
                    input.clear();
                    println!("Enter target qubit {}:", i + 1);
                    io::stdin().read_line(&mut input).unwrap();
                    target.push(input.trim().parse().unwrap_or(0));
                }

                cswap_gate(&mut result, cb, &target);
            } else if gate == "RX" || gate == "RY" || gate == "RZ" {
                let target: usize = parts[1].parse().unwrap();
                input.clear();
                println!("Enter the value of theta: ");
                io::stdin().read_line(&mut input).unwrap();
                let theta: f64 = input
                    .trim()
                    .parse()
                    .expect("Invalid theta, enter a float like 1.57");
                if gate == "RX" {
                    Rxgate(&mut result, target, theta as f64);
                } else if gate == "RY" {
                    rygate(&mut result, target, theta as f64);
                } else if gate == "RZ" {
                    Rzgate(&mut result, target, theta as f64);
                }
            } else {
                if parts.len() < 2 {
                    println!("Invalid input");
                    continue;
                }

                let target: usize = parts[1].parse().unwrap();

                match gate {
                    "H" => hgate(&mut result, target),
                    "X" => xgate(&mut result, target),
                    "Z" => zgate(&mut result, target),
                    "Y" => ygate(&mut result, target),

                    _ => println!("Unknown gate"),
                }
            }
        }

        println!("\nFinal state:");
        for (i, amp) in result.amplitude.iter().enumerate() {
            println!("|{}⟩ = {} + {}i", i, amp.re, amp.im);
        }

        measure_all(&result);
}