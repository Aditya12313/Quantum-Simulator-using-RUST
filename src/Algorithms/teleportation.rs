// use crate::gates::cnot::cnot::cnotgate;
// use crate::gates::h::h::hgate;
// use crate::gates::x::x::xgate;
// use crate::gates::z::z::zgate;

// use crate::measurement::measurement::measure;
// use crate::state_vector::statevector::StateVector;

// use std::f64::consts::PI;
// use std::io;

// pub fn teleportation() {
//     let n = 3;

//     println!("Choose input state:");
//     println!("1 → |0>");
//     println!("2 → |1>");
//     println!("3 → |+>");
//     println!("4 → |->");
//     println!("5 → |i>");

//     let mut input = String::new();
//     io::stdin().read_line(&mut input).unwrap();
//     let choice: usize = input.trim().parse().unwrap_or(1);
//     input.clear();

//     println!("Enter number of shots:");
//     io::stdin().read_line(&mut input).unwrap();
//     let shots: usize = input.trim().parse().unwrap_or(1024);


//     let mut counts = vec![0usize; 2];

//     for _ in 0..shots {
//         let mut sv = StateVector::new_zero(n);

//         // ----------------------------------
//         // Step 1: Prepare input state
//         // ----------------------------------
//         match choice {
//             1 => {}
//             2 => xgate(&mut sv, 0),
//             3 => hgate(&mut sv, 0),
//             4 => {
//                 xgate(&mut sv, 0);
//                 hgate(&mut sv, 0);
//             }
//             5 => {
//                 hgate(&mut sv, 0);
//                 crate::gates::rz::rz::rzgate(&mut sv, 0, PI / 2.0);
//             }
//             _ => {}
//         }

//         // ----------------------------------
//         // Step 2: Bell pair
//         // ----------------------------------
//         hgate(&mut sv, 1);
//         cnotgate(&mut sv, &[1], 2);

//         // ----------------------------------
//         // Step 3: Alice ops
//         // ----------------------------------
//         cnotgate(&mut sv, &[0], 1);
//         hgate(&mut sv, 0);

//         // ----------------------------------
//         // Step 4: Measure
//         // ----------------------------------
//         let outcome = measure(&sv);

//         let m0 = (outcome >> 0) & 1;
//         let m1 = (outcome >> 1) & 1;

//         // Collapse
//         let mut sv = StateVector::from_basis_states(n, vec![outcome]);

//         // ----------------------------------
//         // Step 5: Bob correction
//         // ----------------------------------
//         if m1 == 1 {
//             xgate(&mut sv, 2);
//         }
//         if m0 == 1 {
//             zgate(&mut sv, 2);
//         }

//         // ----------------------------------
//         // Step 6: Final measurement
//         // ----------------------------------
//         let final_outcome = measure(&sv);
//         let q2 = (final_outcome >> 2) & 1;

//         counts[q2] += 1; // ✅ single correct measurement
//     }

//     // ----------------------------------
//     // Results
//     // ----------------------------------
//     let p0 = counts[0] as f64 / shots as f64;
//     let p1 = counts[1] as f64 / shots as f64;

//     println!("\n--- TELEPORTATION RESULT ---");
//     println!("|0> → {:.4}", p0);
//     println!("|1> → {:.4}", p1);

    
// }