use quantum_sim::state_vector::statevector::*;
use quantum_sim::execution::execution::execute;
use quantum_sim::backend::backend::Backend;
use quantum_sim::ir::hir::*;

use num_complex::Complex;
use std::io;

fn read_f64(prompt: &str) -> f64 {
    let mut input = String::new();

    println!("{}", prompt);
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().parse().expect("Invalid number")
}

fn add_gate(
    circuit: &mut Vec<HirOp>,
    gate: GateKind,
    target: usize,
) {
    circuit.push(
        HirCircuit::hir_rep(
            gate,
            vec![target],
            vec![],
            vec![],
        )
    );
}

fn add_cx(
    circuit: &mut Vec<HirOp>,
    control: usize,
    target: usize,
) {
    circuit.push(
        HirCircuit::hir_rep(
            GateKind::CX,
            vec![target],
            vec![control],
            vec![],
        )
    );
}

pub fn teleportation() {

    println!("=================================");
    println!("      QUANTUM TELEPORTATION");
    println!("=================================");

    println!("\nQubit assignment:");
    println!("q0 = Alice's unknown state");
    println!("q1 = Alice's entangled qubit");
    println!("q2 = Bob's qubit");

    /*
        ------------------------------------------------
        STEP 1
        PREPARE UNKNOWN STATE
        ------------------------------------------------

        We will prepare:

            |ψ> = cos(theta/2)|0> + sin(theta/2)|1>

        using RY(theta).

        You can replace this with any state-preparation
        circuit supported by your simulator.
    */

    let theta = read_f64(
        "\nEnter theta for Alice's state (radians):"
    );

    let state = StateVector::new_zero(3);

    let mut circuit: Vec<HirOp> = Vec::new();

    /*
        q0 = unknown state
    */

    circuit.push(
        HirCircuit::hir_rep(
            GateKind::RY,
            vec![0],
            vec![],
            vec![theta],
        )
    );

    /*
        ------------------------------------------------
        STEP 2
        CREATE BELL PAIR
        ------------------------------------------------

        q1 and q2 become:

            (|00> + |11>) / sqrt(2)

    */

    add_gate(
        &mut circuit,
        GateKind::H,
        1,
    );

    add_cx(
        &mut circuit,
        1,
        2,
    );

    /*
        ------------------------------------------------
        STEP 3
        BELL MEASUREMENT CIRCUIT
        ------------------------------------------------

        Alice has q0 and q1.

            CX(q0,q1)
            H(q0)

    */

    add_cx(
        &mut circuit,
        0,
        1,
    );

    add_gate(
        &mut circuit,
        GateKind::H,
        0,
    );

    /*
        ------------------------------------------------
        EXECUTE BEFORE MEASUREMENT
        ------------------------------------------------
    */

    let size = 1usize << 3;

    let mut backend = Backend {
        state,
        scratch: vec![
            Complex::new(0.0, 0.0);
            size
        ],
        classical:vec![0; 2],
    };

    println!("\nExecuting teleportation circuit up to measurement...");
    execute(
        circuit,
        &mut backend,
    );

    println!("\nState before Alice's measurements:");

    for (index, amplitude) in
        backend.get_state().amplitude.iter().enumerate()
    {
        if amplitude.norm() > 1e-10 {

            println!(
                "|{:03b}> : {:?}",
                index,
                amplitude
            );
        }
    }

    /*
        ------------------------------------------------
        STEP 4
        MID-CIRCUIT MEASUREMENTS
        ------------------------------------------------

        Alice measures:

            q0 -> c0
            q1 -> c1

        IMPORTANT:

        Use your HirMeasure representation here.

        Assuming your HirMeasure constructor is:

            HirMeasure {
                qubit: ...,
                cbit: ...
            }

        adjust the constructor if your actual struct
        uses a different field representation.
    */

    let mut measurement_circuit: Vec<HirOp> = Vec::new();

    measurement_circuit.push(
        HirOp::Measure(
            HirMeasure {
                qubit: 0,
                cbit: 0,
            }
        )
    );

    measurement_circuit.push(
        HirOp::Measure(
            HirMeasure {
                qubit: 1,
                cbit: 1,
            }
        )
    );

    /*
        Execute the two mid-circuit measurements.
    */

    execute(
        measurement_circuit,
        &mut backend,
    );

    /*
        ------------------------------------------------
        STEP 5
        READ CLASSICAL RESULTS
        ------------------------------------------------

        This part depends on where your simulator currently
        stores classical measurement results.

        Conceptually:

            m0 = measurement result of q0
            m1 = measurement result of q1

    */

    /*
        Replace these with your actual classical-bit
        retrieval mechanism.

        For example:

            let m0 = backend.get_classical_bit(0);
            let m1 = backend.get_classical_bit(1);
    */

    let m0 = backend.get_classical_bit(0);
    let m1 = backend.get_classical_bit(1);

    println!("\nAlice's measurement results:");
    println!("q0 -> c0 = {}", m0);
    println!("q1 -> c1 = {}", m1);

    /*
        ------------------------------------------------
        STEP 6
        BOB'S CLASSICAL CORRECTIONS
        ------------------------------------------------

        Teleportation correction table:

        c0 c1
        ----
         0  0  -> I
         0  1  -> X
         1  0  -> Z
         1  1  -> XZ

        q2 is Bob's qubit.
    */

    let mut correction_circuit: Vec<HirOp> = Vec::new();

    /*
        If c1 == 1:
            X(q2)
    */

    if m1 == 1 {
        add_gate(
            &mut correction_circuit,
            GateKind::X,
            2,
        );
    }

    /*
        If c0 == 1:
            Z(q2)
    */

    if m0 == 1 {
        add_gate(
            &mut correction_circuit,
            GateKind::Z,
            2,
        );
    }

    /*
        Execute Bob's corrections.
    */

    execute(
        correction_circuit,
        &mut backend,
    );

    /*
        ------------------------------------------------
        STEP 7
        FINAL STATE
        ------------------------------------------------
    */

    println!("\nFinal state after Bob's correction:");

    for (index, amplitude) in
        backend.get_state().amplitude.iter().enumerate()
    {
        if amplitude.norm() > 1e-10 {

            println!(
                "|{:03b}> : {:?}",
                index,
                amplitude
            );
        }
    }

    println!("\nTeleportation completed.");
}

pub fn main(){
    teleportation();
}