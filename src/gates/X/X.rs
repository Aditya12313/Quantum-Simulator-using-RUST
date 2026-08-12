use crate::state_vector::statevector::StateVector;
use num_complex::Complex;

pub fn xgate(sv: &mut StateVector,result: &mut Vec<Complex<f64>>, target:usize){
    let n=sv.n;
    let size:usize=1<<n;
    result.fill(Complex::new(0.0, 0.0));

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
    std::mem::swap(&mut sv.amplitude, result);
}
