use crate::gates::CNOT::CNOT::cnotgate;
use crate::gates::CSWAP::CSWAP::cswap_gate;
use crate::gates::CZ::cz::czgate;
use crate::gates::H::H::hgate;
use crate::gates::Rx::rx::Rxgate;
use crate::gates::Ry::ry::rygate;
use crate::gates::Rz::rz::Rzgate;
use crate::gates::X::X::xgate;
use crate::gates::Y::Y::ygate;
use crate::gates::Z::Z::zgate;
use crate::measurement::measurement::measure_all;
use crate::representation::index_to_bin;
use crate::state_vector::statevector::StateVector;
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Gate {
    H,
    X,
    Y,
    Z,
    Rx,
    Ry,
    Rz,
    Cnot,
    Mcnot,
    Cswap,
    Cz,
}

impl Gate {
    fn from_token(token: &str) -> Option<Self> {
        match token.to_ascii_uppercase().as_str() {
            "H" => Some(Self::H),
            "X" => Some(Self::X),
            "Y" => Some(Self::Y),
            "Z" => Some(Self::Z),
            "RX" => Some(Self::Rx),
            "RY" => Some(Self::Ry),
            "RZ" => Some(Self::Rz),
            "CNOT" => Some(Self::Cnot),
            "MCNOT" => Some(Self::Mcnot),
            "CSWAP" => Some(Self::Cswap),
            "CZ" => Some(Self::Cz),
            _ => None,
        }
    }
}

fn parse_usize_or_default(value: &str) -> usize {
    value.parse().unwrap_or(0)
}

pub fn circuit_builder() {
    let mut input = String::new();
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
        println!("Enter a gate command (or B to break):");
        io::stdin().read_line(&mut ans).unwrap();
        let ans = ans.trim();

        if ans == "B" {
            break;
        }

        let parts: Vec<&str> = ans.split_whitespace().collect();
        if parts.is_empty() {
            println!("Invalid input");
            continue;
        }

        let gate = match Gate::from_token(parts[0]) {
            Some(gate) => gate,
            None => {
                println!("Unknown gate");
                continue;
            }
        };

        match gate {
            Gate::Mcnot => {
                input.clear();
                println!("Enter number of control qubits:");
                io::stdin().read_line(&mut input).unwrap();
                let qb: usize = input.trim().parse().unwrap_or(0);

                let mut control = Vec::new();
                for i in 0..qb {
                    input.clear();
                    println!("Enter control qubit {}:", i);
                    io::stdin().read_line(&mut input).unwrap();
                    control.push(parse_usize_or_default(input.trim()));
                }

                input.clear();
                println!("Enter target qubit:");
                io::stdin().read_line(&mut input).unwrap();
                let target: usize = parse_usize_or_default(input.trim());

                cnotgate(&mut result, &control, target);
            }
            Gate::Cswap => {
                println!("Enter control qubit:");
                io::stdin().read_line(&mut input).unwrap();
                let cb: usize = parse_usize_or_default(input.trim());

                let mut target = Vec::new();
                for i in 0..2 {
                    input.clear();
                    println!("Enter target qubit {}:", i + 1);
                    io::stdin().read_line(&mut input).unwrap();
                    target.push(parse_usize_or_default(input.trim()));
                }

                cswap_gate(&mut result, cb, &target);
            }
            Gate::Rx | Gate::Ry | Gate::Rz => {
                if parts.len() < 2 {
                    println!("Invalid input");
                    continue;
                }

                let target: usize = parse_usize_or_default(parts[1]);
                input.clear();
                println!("Enter the value of theta: ");
                io::stdin().read_line(&mut input).unwrap();
                let theta: f64 = input
                    .trim()
                    .parse()
                    .expect("Invalid theta, enter a float like 1.57");

                match gate {
                    Gate::Rx => Rxgate(&mut result, target, theta),
                    Gate::Ry => rygate(&mut result, target, theta),
                    Gate::Rz => Rzgate(&mut result, target, theta),
                    _ => unreachable!(),
                }
            }
            Gate::Cnot | Gate::Cz => {
                if parts.len() < 3 {
                    println!("Invalid input");
                    continue;
                }

                let control: usize = parse_usize_or_default(parts[1]);
                let target: usize = parse_usize_or_default(parts[2]);

                match gate {
                    Gate::Cnot => cnotgate(&mut result, &[control], target),
                    Gate::Cz => czgate(&mut result, control, target),
                    _ => unreachable!(),
                }
            }
            Gate::H | Gate::X | Gate::Y | Gate::Z => {
                if parts.len() < 2 {
                    println!("Invalid input");
                    continue;
                }

                let target: usize = parse_usize_or_default(parts[1]);

                match gate {
                    Gate::H => hgate(&mut result, target),
                    Gate::X => xgate(&mut result, target),
                    Gate::Y => ygate(&mut result, target),
                    Gate::Z => zgate(&mut result, target),
                    _ => unreachable!(),
                }
            }
        }
    }

    println!("\nFinal state:");
    for (i, amp) in result.amplitude.iter().enumerate() {
        println!("|{}⟩ = {} + {}i", index_to_bin(i, n), amp.re, amp.im);
    }

    measure_all(&result);
}
