use crate::state_vector::statevector::StateVector;
use num_complex::Complex;

pub fn hgate(sv: &mut StateVector, target: usize) {
    let n = sv.n;
    let size = 1 << n;

    let mut result = vec![Complex::new(0.0, 0.0); size];
    let inv_sqrt = 1.0 / (2.0_f64).sqrt();

    for i in 0..size {
        let amp = sv.amplitude[i];

        if amp == Complex::new(0.0, 0.0) {
            continue;
        }

        let bit = (i >> target) & 1;
        let same = i;
        let flipped = i ^ (1 << target);

        if bit == 0 {
            result[same] += amp * inv_sqrt;
            result[flipped] += amp * inv_sqrt;
        } else {
            result[flipped] += amp * inv_sqrt;
            result[same] -= amp * inv_sqrt;
        }
    }
    sv.amplitude = result;
}

