use crate::state_vector::statevector::StateVector;
use num_complex::Complex;

pub fn swap_gate(
    sv: &mut StateVector,
    result: &mut Vec<Complex<f64>>,
    target: &[usize],
) {
    let n = sv.n;
    let size: usize = 1 << n;

    result.fill(Complex::new(0.0, 0.0));

    for i in 0..size {
        let amp = sv.amplitude[i];

        let bit1 = (i >> target[0]) & 1;
        let bit2 = (i >> target[1]) & 1;

        let swapped = if bit1 != bit2 {
            i ^ ((1 << target[0]) | (1 << target[1]))
        } else {
            i
        };

        result[swapped] += amp;
    }

    std::mem::swap(&mut sv.amplitude, result);
}