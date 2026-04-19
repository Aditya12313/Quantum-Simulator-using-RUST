    use crate::state_vector::statevector::StateVector;
  
    pub fn cnotgate(sv: &mut StateVector,control:&[usize],target:usize){
    let size = sv.amplitude.len();
    let mut result = vec![num_complex::Complex::new(0.0, 0.0); size];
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

    sv.amplitude = result;
    }
