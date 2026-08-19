use crate::state_vector::statevector::StateVector;
use num_complex::Complex;
use rayon::prelude::*;

pub fn rzgate(sv: &mut StateVector, target: usize, theta: f64) {
    assert!(
        target < sv.n,
        "Target qubit {} is out of range for {} qubits",
        target,
        sv.n
    );

    let mask = 1usize << target;
    let half_theta = theta * 0.5;
    let phase0 = Complex::new(0.0, -half_theta).exp();
    let phase1 = Complex::new(0.0, half_theta).exp();

    sv.amplitude
        .par_iter_mut()
        .enumerate()
        .for_each(|(index, amplitude)| {
            let phase = if (index & mask) == 0 {
                phase0
            } else {
                phase1
            };

            *amplitude *= phase;
        });
}
