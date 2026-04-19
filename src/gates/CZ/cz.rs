use crate::state_vector::statevector::StateVector;
use num_complex::Complex;

pub fn czgate(sv: &mut StateVector, control: usize, target: usize) {
    let size = 1 << sv.n;

    for i in 0..size {
        let control_bit = (i >> control) & 1;
        let target_bit = (i >> target) & 1;

        if control_bit == 1 && target_bit == 1 {
            sv.amplitude[i] *= Complex::new(-1.0, 0.0); // phase flip
        }
    }
}