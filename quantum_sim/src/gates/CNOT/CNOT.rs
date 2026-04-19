    use crate::state_vector::statevector::StateVector;
  
    pub fn cnotgate(sv: &mut StateVector,control:&[usize],target:usize){
        
            let size = sv.amplitude.len();
    let mut result = sv.amplitude.clone();

    for i in 0..size {
        let mut all_one = true;

        for &c in control {
            if ((i >> c) & 1) == 0 {
                all_one = false;
                break;
            }
        }

        if all_one {
            let j = i ^ (1 << target);

            
            if i < j {
                let temp = result[i];
                result[i] = result[j];
                result[j] = temp;
            }
        }
    }

    sv.amplitude = result;
    }
