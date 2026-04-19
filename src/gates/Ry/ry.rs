use crate::state_vector::statevector::StateVector;
use num_complex::Complex;

pub fn rygate(sv: &mut StateVector, target: usize,theta: f64){
    let n=sv.n;
    let size=1<<n;
    let mut result=vec![Complex::new(0.0,0.0);size];
    let cos=(theta/2 as f64).cos();
    let sin=(theta/2 as f64).sin();
    for i in 0..size{
        let amp=sv.amplitude[i];
        let bit=(i>>target)&1;
        let same=i;
        let flipped=i^(1<<target);
        if bit==0{
            result[same]+=amp*cos;
            result[flipped]+=amp*sin;
        }
        else{
            result[same]-=amp*sin;
            result[flipped]+=amp*cos;
        }
    }
    sv.amplitude=result;
}