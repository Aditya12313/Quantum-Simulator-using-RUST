use crate::state_vector::statevector::StateVector;
use num_complex::Complex;

pub fn xgate(sv: &mut StateVector, target: usize)  {
    let n = sv.n;
    let size: usize = 1 << n;

    let mut result = vec![Complex::new(0.0, 0.0); size];

    for i in 0..size {
        let amp = sv.amplitude[i];

        if amp == Complex::new(0.0, 0.0) {
            continue;
        }

        // flip target bit
        let flipped = i ^ (1 << target);

        result[flipped] += amp;
    }

    // return new StateVector
    sv.amplitude = result;
}
