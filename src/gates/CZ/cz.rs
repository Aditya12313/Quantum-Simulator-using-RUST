use crate::state_vector::statevector::StateVector;
use num_complex::Complex;

pub fn czgate(sv: &mut StateVector, control: usize,result: &mut Vec<Complex<f64>>, target: usize) {
    let size = 1 << sv.n;
     result.fill(Complex::new(0.0, 0.0));
    for i in 0..size {
        let control_bit = (i >> control) & 1;
        let target_bit = (i >> target) & 1;
        let amp= sv.amplitude[i];
        if control_bit == 1 && target_bit == 1 {
           result[i] += amp*Complex::new(-1.0, 0.0); 
        } else {
           result[i] += amp;
        }
    }
    std::mem::swap(&mut sv.amplitude, result);
}
