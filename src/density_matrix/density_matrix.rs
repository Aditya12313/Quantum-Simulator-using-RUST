use crate::state_vector::statevector::*;
use num_complex::Complex;
use crate::gates::h::h_dm::hgate;
use crate::gates::rx::rx_dm::rxgate;
use crate::gates::ry::ry_dm::rygate;
use crate::gates::rz::rz_dm::rzgate;
use crate::gates::x::x_dm::xgate;
use crate::gates::y::y_dm::ygate;
use crate::gates::z::z_dm::zgate;
use crate::gates::cnot::cnot_dm::cnotgate;
use crate::gates::cswap::cswap_dm::cswap_gate;
use crate::gates::cz::cz_dm::czgate;
use crate::gates::s::s_dm::sgate;
use crate::gates::t::t_dm::tgate;
use crate::gates::swap::swap_dm::swap_gate;
use crate::backend::backend::*;
pub struct densitymatrix {
    pub n: usize,
    pub data: Vec<Complex<f64>>,
}
impl densitymatrix {
    fn to_fixed_binary(a: u32, b: usize) -> String {
        format!("{:0width$b}", a, width = b)
    }
    pub fn pure_state(sv: &StateVector) -> Self {
        let n = sv.n;
        let size = 1usize << n;
        let dmsize = size * size;
        let ket = sv.ket();
        let bra= sv.bra();
        let mut dm = vec![Complex::new(0.0, 0.0); dmsize];

        for i in 0..size {
            for j in 0..size {
                let idx = i * size + j;
                dm[idx] = ket.amplitude[i] * bra.amplitude[j];
            }
        }
        Self { n, data: dm }
    }
    pub fn maximally_mixed(n: usize) -> Self {
        let size = 1usize << n;
        let dmsize = size * size;
        let mut dm = vec![Complex::new(0.0, 0.0); dmsize];
        let val = 1.0 / size as f64;
        for i in 0..dmsize {
            if i % (size + 1) == 0 {
                dm[i] = Complex::new(val, 0.0);
            }
        }
        Self{n, data:dm}
    }
    pub fn partial_trace(dm: &densitymatrix, x: usize, q: usize) -> densitymatrix {
        let n = dm.data.len() >> 2;
        let mut new_dm = vec![Complex::new(0.0, 0.0); n];
        let dmsize = dm.data.len();
        for idx in 0..n {
            let mut binary :Vec<char>= Self::to_fixed_binary(idx as u32, (n as f64).log2() as usize).chars().collect();
            binary.reverse();
            let mut s = vec!['\0'; (dmsize as f64).log2() as usize];
            let mut t = vec!['\0'; (dmsize as f64).log2() as usize];
            let mut i = 0;
            let mut y = 0;

            for j in 0..s.len() {
                if j == x + y * q {
                    s[j] = '0';
                    y += 1;
                } else {
                    s[j] = binary[i];
                    i += 1;
                }
            }

            // Reverse s
            s.reverse();

            // Convert to String
            let s: String = s.into_iter().collect();
              i = 0;
              y = 0;

            for j in 0..t.len() {
                if j == x + y * q {
                    t[j] = '1';
                    y += 1;
                } else {
                    t[j] = binary[i];
                    i += 1;
                }
            }

            // Reverse t
            t.reverse();

            // Convert to String
            let t: String = t.into_iter().collect();
            let i1=usize::from_str_radix(&s, 2).unwrap();
            let i2=usize::from_str_radix(&t, 2).unwrap();

            new_dm[idx]=dm.data[i1]+dm.data[i2];
        }
        return densitymatrix{n:n, data:new_dm};
    }
    pub fn print_dm(dm:&densitymatrix){
        let n=dm.data.len();
        let plen=(n as f64).sqrt() as usize;
        let mut i=0;
        while i<n{
            for j in 0..plen{
                print!("{:.6}   ",dm.data[i]);
                i+=1;
            }
            println!();
        }
    }
}
impl QuantumState for densitymatrix{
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
