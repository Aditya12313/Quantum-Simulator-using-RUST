use crate::gates::CNOT::CNOT::cnotgate;

use crate::gates::H::H::hgate;

use crate::gates::Ry::ry::rygate;

use crate::gates::X::X::xgate;

use crate::gates::Z::Z::zgate;
use crate::measurement::measurement::{ measure, measure_all};
use crate::state_vector::statevector::StateVector;

use std::f64::consts::PI;
use std::io;
  pub fn teleportation(){
      println!("Enter number of qubits (>=3):");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();
    input.clear();

    if n < 3 {
        println!("Teleportation requires at least 3 qubits.");
        return;
    }

    println!("Enter number of shots:");
    io::stdin().read_line(&mut input).unwrap();
    let shots: usize = input.trim().parse().unwrap();
    input.clear();

    let mut zero = 0;
    let mut one = 0;

    let theta = PI / 4.0;


    for _ in 0..shots {
        // ----------------------------------
        // Step 0: initialize |000...0>
        // ----------------------------------
        let mut sv = StateVector::new_zero(n);

        // ----------------------------------
        // Step 1: prepare state on q0
        // ----------------------------------
        rygate(&mut sv, 0, theta);

        // ----------------------------------
        // Step 2: Bell pair (q1, q2)
        // ----------------------------------
        hgate(&mut sv, 1);
        cnotgate(&mut sv, &[1], 2); // ✅ slice instead of vec

        // ----------------------------------
        // Step 3: Alice ops
        // ----------------------------------
        cnotgate(&mut sv, &[0], 1);
        hgate(&mut sv, 0);

        // ----------------------------------
        // Step 4: measure (q0, q1)
        // ----------------------------------
        let outcome = measure(&sv);

        let m0 = (outcome >> 0) & 1;
        let m1 = (outcome >> 1) & 1;

        // collapse to measured state
        let mut sv = StateVector::from_basis_states(n, vec![outcome]);

        // ----------------------------------
        // Step 5: Bob correction
        // ----------------------------------
        if m1 == 1 {
            xgate(&mut sv, 2);
        }
        if m0 == 1 {
            zgate(&mut sv, 2);
        }

        // ----------------------------------
        // Step 6: measure final state
        // ----------------------------------
        let final_outcome = measure(&sv);

        // extract q2 (IMPORTANT FIX)
        let q2_bit = (final_outcome >> 2) & 1;

        if q2_bit == 0 {
            zero += 1;
        } else {
            one += 1;
        }
    }

    // ----------------------------------
    // Final comparison (KEY PART)
    // ----------------------------------
    println!("\n--- Teleportation Verification ---");

    let observed_0 = zero as f64 / shots as f64;
    let observed_1 = one as f64 / shots as f64;

    let expected_0 = (theta / 2.0).cos().powi(2);
    let expected_1 = (theta / 2.0).sin().powi(2);

    println!("Expected:");
    println!("q2 = 0 → {:.4}", expected_0);
    println!("q2 = 1 → {:.4}", expected_1);

    println!("\nObserved:");
    println!("q2 = 0 → {:.4}", observed_0);
    println!("q2 = 1 → {:.4}", observed_1);


  }
  