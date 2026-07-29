//  Include Diagnosis
use crate::representation::index_to_bin;
use num_complex::Complex;
use crate::backend::statevector_backend::StatevectorBackend;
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
