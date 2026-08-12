use crate::state_vector::statevector::StateVector;
use num_complex::Complex;

pub fn rxgate(sv: &mut StateVector,  result: &mut Vec<Complex<f64>>,target: usize, theta: f64) {
    let n = sv.n;
    let size = 1 << n;

   result.fill(Complex::new(0.0, 0.0));
    let cos = (theta / 2.0).cos();
    let sin = (theta / 2.0).sin();

    for i in 0..size {
        let amp = sv.amplitude[i];

        if amp == Complex::new(0.0, 0.0) {
            continue;
        }

        let bit = (i >> target) & 1;
        let same = i;
        let flipped = i ^ (1 << target);

        if bit == 0 {
            result[same] += amp * cos;
            result[flipped] += amp * Complex::new(0.0, -sin);
        } else {
            result[flipped] += amp * cos;
            result[same] += amp * Complex::new(0.0, -sin);
        }
    }
    std::mem::swap(&mut sv.amplitude, result);
}