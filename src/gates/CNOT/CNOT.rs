    use crate::state_vector::statevector::StateVector;
  use num_complex::Complex;
    pub fn cnotgate(sv: &mut StateVector,control:&[usize], result: &mut Vec<Complex<f64>>,
    target: usize,
) {
    let n = sv.n;
    let size = 1 << n;
    result.fill(Complex::new(0.0, 0.0));
    for i in 0..size {
        let mut all_one = true;

        for &c in control {
            if ((i >> c) & 1) == 0 {
                all_one = false;
                break;
            }
        }

        if all_one {
            let flipped=i^(1<<target);
            result[flipped]+=sv.amplitude[i];
        }
        else{
            result[i]+=sv.amplitude[i];
        }
       
    }

    std::mem::swap(&mut sv.amplitude, result);
    }
