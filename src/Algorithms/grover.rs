use quantum_sim::state_vector::statevector::*;
use quantum_sim::execution::execution::execute;
use quantum_sim::backend::backend::Backend;
use quantum_sim::ir::hir::*;
use std::io;

fn read_usize(prompt: &str) -> usize {
    let mut input = String::new();

    println!("{}", prompt);
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().parse().expect("Invalid number")
}

fn read_string(prompt: &str) -> String {
    let mut input = String::new();

    println!("{}", prompt);
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}

/*
    Convert a Big Endian bitstring into the integer index
    used by the simulator.

    Example:

    "001" -> 1
    "010" -> 2
    "101" -> 5
*/
fn big_endian_to_index(state: &str) -> usize {
    usize::from_str_radix(state, 2).expect("Invalid binary state")
}


/*
    Add a single-qubit gate to the HIR circuit.
*/
fn add_single_gate(
    circuit: &mut Vec<HirOp>,
    gate: GateKind,
    target: usize,
) {
    circuit.push(HirCircuit::hir_rep(
        gate,
        vec![target],
        vec![],
        vec![],
    ));
}


/*
    Add a CX gate.
*/
fn add_cx(
    circuit: &mut Vec<HirOp>,
    control: usize,
    target: usize,
) {
    circuit.push(HirCircuit::hir_rep(
        GateKind::CX,
        vec![target],
        vec![control],
        vec![],
    ));
}


/*
    Apply H to every qubit.
*/
fn apply_hadamards(
    circuit: &mut Vec<HirOp>,
    n: usize,
) {
    for q in 0..n {
        add_single_gate(circuit, GateKind::H, q);
    }
}


/*
    Phase oracle for a single target state.

    For example target = 101.

    We want:

        |101> -> -|101>

    while leaving every other basis state unchanged.

    The implementation below uses X gates to convert the target
    into an all-ones state and then applies a multi-controlled Z
    using the available controlled gates.

    For n=2:
        H
        CZ
        H

    For n=3:
        H(target)
        CCX(...)
        H(target)
*/
fn add_phase_oracle(
    circuit: &mut Vec<HirOp>,
    n: usize,
    target_state: usize,
) {
    /*
        First transform the target state into |111...1>.

        If target bit = 0, apply X.
        If target bit = 1, do nothing.
    */

    for q in 0..n {
        let bit = (target_state >> q) & 1;

        if bit == 0 {
            add_single_gate(circuit, GateKind::X, q);
        }
    }

    if n == 1 {
        /*
            For one qubit, Z directly performs the phase flip.
        */
        add_single_gate(circuit, GateKind::Z, 0);
    }
    else if n == 2 {
        /*
            CZ applies -1 to |11>.
        */
        circuit.push(HirCircuit::hir_rep(
            GateKind::CZ,
            vec![1],
            vec![0],
            vec![],
        ));
    }
    else if n == 3 {
        /*
            CCX with the target qubit surrounded by H:

                H(target)
                CCX(control1, control2, target)
                H(target)

            This implements a CCZ.
        */

        add_single_gate(circuit, GateKind::H, 2);

        circuit.push(HirCircuit::hir_rep(
            GateKind::CX,
            vec![2],
            vec![0, 1],
            vec![],
        ));

        add_single_gate(circuit, GateKind::H, 2);
    }
    else {
        panic!(
            "Current Grover oracle implementation supports up to 3 qubits"
        );
    }

    /*
        Undo the X transformations.
    */

    for q in 0..n {
        let bit = (target_state >> q) & 1;

        if bit == 0 {
            add_single_gate(circuit, GateKind::X, q);
        }
    }
}


/*
    Grover diffusion operator.

        D = 2|s><s| - I

    Implemented as:

        H^n
        X^n
        phase flip |000...0>
        X^n
        H^n
*/
fn add_diffusion(
    circuit: &mut Vec<HirOp>,
    n: usize,
) {
    /*
        H^n
    */
    apply_hadamards(circuit, n);

    /*
        X^n
    */
    for q in 0..n {
        add_single_gate(circuit, GateKind::X, q);
    }

    /*
        Phase flip |000...0>.

        Convert |000> to |111> using X gates,
        apply multi-controlled Z,
        then undo X.
    */

    if n == 1 {
        add_single_gate(circuit, GateKind::Z, 0);
    }
    else if n == 2 {
        circuit.push(HirCircuit::hir_rep(
            GateKind::CZ,
            vec![1],
            vec![0],
            vec![],
        ));
    }
    else if n == 3 {
        add_single_gate(circuit, GateKind::H, 2);

        circuit.push(HirCircuit::hir_rep(
            GateKind::CX,
            vec![2],
            vec![0, 1],
            vec![],
        ));

        add_single_gate(circuit, GateKind::H, 2);
    }

    /*
        Undo X^n
    */
    for q in 0..n {
        add_single_gate(circuit, GateKind::X, q);
    }

    /*
        H^n
    */
    apply_hadamards(circuit, n);
}


pub fn grover() {

    let n = read_usize("Enter number of qubits:");

    /*
        Example input:

        101

        Multiple targets can be added by separating them
        with spaces:

        001 101
    */

    let target_input =
        read_string("Enter the target states (Big endian):");

    let target_states: Vec<usize> = target_input
        .split_whitespace()
        .map(big_endian_to_index)
        .collect();

    /*
        Validate target states.
    */

    for target in &target_states {
        if *target >= (1usize << n) {
            panic!("Target state does not fit in {} qubits", n);
        }
    }

    println!("\nTarget states:");

    for target in &target_states {
        println!("{:0width$b}", target, width = n);
    }

    /*
        Start in |000...0>
    */

    let state = StateVector::new_zero(n);

    let mut circuit: Vec<HirOp> = Vec::new();

    /*
        ------------------------------------------------
        INITIAL SUPERPOSITION
        ------------------------------------------------

        |000...0>
              ↓ H^n
        uniform superposition
    */

    apply_hadamards(&mut circuit, n);


    /*
        ------------------------------------------------
        GROVER ITERATIONS
        ------------------------------------------------

        r ≈ π/4 sqrt(N/M)

        N = 2^n
        M = number of target states
    */

    let total_states = 1usize << n;
    let num_targets = target_states.len();

    let iterations =
        ((std::f64::consts::PI / 4.0)
            * ((total_states as f64 / num_targets as f64).sqrt()))
        .round() as usize;

    println!("\nNumber of Grover iterations: {}", iterations);

    for _ in 0..iterations {

        /*
            Oracle
        */

        for target in &target_states {
            add_phase_oracle(
                &mut circuit,
                n,
                *target,
            );
        }

        /*
            Diffusion
        */

        add_diffusion(
            &mut circuit,
            n,
        );
    }

    /*
        Print HIR before execution.
    */

    println!("\nHIR Circuit:");

    for (i, op) in circuit.iter().enumerate() {
        println!("{}: {:?}", i, op);
    }

    /*
        ------------------------------------------------
        EXECUTION
        ------------------------------------------------
    */

    let size = 1usize << n;

    let mut backend = Backend {
        state,
        scratch: vec![
            num_complex::Complex::new(0.0, 0.0);
            size
        ],
    };

    execute(
        circuit,
        &mut backend,
    );

    /*
        ------------------------------------------------
        FINAL STATE
        ------------------------------------------------
    */

    println!("\nFinal state:");

    for (index, amplitude) in
        backend.get_state().amplitude.iter().enumerate()
    {
        if amplitude.norm() > 1e-10 {

            println!(
                "|{:0width$b}> : {:?}  probability = {:.6}",
                index,
                amplitude,
                amplitude.norm_sqr(),
                width = n
            );
        }
    }
}

pub fn main(){
    grover();
}