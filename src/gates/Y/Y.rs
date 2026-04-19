    use crate::state_vector::statevector::StateVector;
    use num_complex::Complex;

    pub fn ygate(sv:&mut StateVector, target:usize){
        let n=sv.n;
        let size:usize=1<<n;
        let mut result=vec![Complex::new(0.0,0.0);size];
        for i in 0..size{
            let amp=sv.amplitude[i];
            let bit=(i>>target)&1;
            let flipped=i^(1<<target);
            if bit==0{
                result[flipped]+=amp*Complex::new(0.0,1.0);

            }else{
                result[flipped]+=amp*Complex::new(0.0,-1.0);
            }
        }
        sv.amplitude = result;
    }
   