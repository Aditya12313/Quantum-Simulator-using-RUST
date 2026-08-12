//  Include Diagnosis
use crate::representation::index_to_bin;
use num_complex::Complex;
use crate::gates::cnot::cnot::cnotgate;
use crate::gates::cswap::cswap::cswap_gate;
use crate::gates::cz::cz::czgate;
use crate::gates::h::h::hgate;
use crate::gates::rx::rx::rxgate;
use crate::gates::ry::ry::rygate;
use crate::gates::rz::rz::rzgate;
use crate::gates::x::x::xgate;
use crate::gates::y::y::ygate;
use crate::gates::z::z::zgate;
use crate::gates::s::s::sgate;
use crate::gates::t::t::tgate;
use crate::gates::swap::swap::swap_gate;
use crate::backend::backend::*;
pub struct StateVector {
    pub n: usize,
    pub amplitude: Vec<Complex<f64>>,
}
pub struct Ket{
    pub amplitude:Vec<Complex<f64>>
}
pub struct Bra{
    pub amplitude:Vec<Complex<f64>>
}
impl StateVector {
    pub fn new_zero(n: usize) -> Self {
        let size = 1 << n;
        let mut amplitude = vec![Complex::new(0.0, 0.0); size];

        amplitude[0] = Complex::new(1.0, 0.0); // |000...0>
        StateVector{n,amplitude}
    }

    pub fn from_basis_states(n: usize, states: Vec<usize>) -> Self {
        let size = 1 << n;
        let mut amplitude = vec![Complex::new(0.0, 0.0); size];

        let k = states.len();
        let amp_val = 1.0 / (k as f64).sqrt();

        for idx in states {
            amplitude[idx] = Complex::new(amp_val, 0.0);
        }

        StateVector { n, amplitude }
    }
    pub fn bin_to_int(bin: &str) -> usize {
        let mut res = 0;
        for c in bin.chars() {
            res = (res << 1) | (c as usize - '0' as usize);
        }
        res
    }
    pub fn ket(&self)->Ket{
        Ket{
           amplitude: self.amplitude.clone(),
        }
    }
    pub fn bra(&self)->Bra{
        Bra{
            amplitude:self.amplitude.iter().map(|x| x.conj()).collect(),
        }
    }
}

impl QuantumState for StateVector{
    fn apply_h(&mut self,scratch: &mut Vec<Complex<f64>>,target:usize){
        hgate(self,scratch,target);
    }
    fn apply_x(&mut self,scratch: &mut Vec<Complex<f64>>,target:usize){
        xgate(self,scratch,target);
    }
    fn apply_z(&mut self,scratch: &mut Vec<Complex<f64>>,target:usize){
        zgate(self,scratch,target);
    }
    fn apply_y(&mut self,scratch: &mut Vec<Complex<f64>>,target:usize){
        ygate(self,scratch,target);
    }
    fn apply_rx(&mut self,scratch: &mut Vec<Complex<f64>>,target:usize,theta:f64){
        rxgate(self,scratch,target,theta);
    }
    fn apply_ry(&mut self,scratch: &mut Vec<Complex<f64>>,target:usize,theta:f64){
        rygate(self,scratch,target,theta);
    }
    fn apply_rz(&mut self,scratch: &mut Vec<Complex<f64>>,target:usize,theta:f64){
        rzgate(self,scratch,target,theta);
    }
    fn apply_cnot(&mut self,controls: &[usize],scratch: &mut Vec<Complex<f64>>,target:usize){
        cnotgate(self,controls,scratch,target);
    }
    fn apply_cswap(&mut self,scratch: &mut Vec<Complex<f64>>,control:usize,targets: &[usize]){
        cswap_gate(self,scratch,control,targets);
    }
    fn apply_cz(&mut self,control:usize,scratch: &mut Vec<Complex<f64>>, target:usize){
        czgate(self,control,scratch,target);
    }
    fn apply_s(&mut self,scratch: &mut Vec<Complex<f64>>, target:usize){
        sgate(self,scratch,target);
    }
    fn apply_t(&mut self,scratch: &mut Vec<Complex<f64>>, target:usize){
        tgate(self,scratch,target);
    }
    fn apply_swap(&mut self,scratch: &mut Vec<Complex<f64>>,targets: &[usize]){
        swap_gate(self,scratch,targets);
    }
}
