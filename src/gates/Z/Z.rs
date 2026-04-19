use crate::state_vector::statevector::StateVector;
use num_complex::Complex;

pub fn zgate(sv: &mut StateVector, target:usize){
    let n=sv.n;
    let size:usize=1<<n;
    let mut result=vec![Complex::new(0.0, 0.0);size];
    for i in 0..size{
        let amp=sv.amplitude[i];
        let bit=(i>>target)&1;
        if bit==0{
            result[i]+=amp;
        }
        else {
            result[i]-=amp;
        }
    }
    sv.amplitude=result;
}
