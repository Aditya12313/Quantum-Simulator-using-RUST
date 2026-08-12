use crate::state_vector::statevector::StateVector;
use num_complex::Complex;

pub fn sgate(sv: &mut StateVector,result: &mut Vec<Complex<f64>>, target:usize){
    let n=sv.n;
    let size:usize=1<<n;
    result.fill(Complex::new(0.0, 0.0));
    
    for i in 0..size{
        let amp=sv.amplitude[i];
        let bit=(i>>target)&1;
        if bit==0{
            result[i]+=amp;
        }
        else {
            result[i]+=amp*Complex::new(0.0,1.0);
        }
    }
    std::mem::swap(&mut sv.amplitude, result);
}
