//  Include Diagnosis
use crate::representation::index_to_bin;
use num_complex::Complex;

pub struct StateVector {
    pub n: usize,
    pub amplitude: Vec<Complex<f64>>,
}

impl StateVector {
    pub fn new_zero(n: usize) -> Self {
        let size = 1 << n;
        let mut amplitude = vec![Complex::new(0.0, 0.0); size];

        amplitude[0] = Complex::new(1.0, 0.0); // |000...0>

        StateVector { n, amplitude }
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
    pub fn is_normalised(&self) -> bool {
        let mut sum = 0.0;
        for amp in &self.amplitude {
            sum += amp.norm_sqr();
        }
        let epsilon = 1e-9;
        return (sum - 1.0).abs() < epsilon;
    }
    pub fn print_state(&self) {
        for (i, amp) in self.amplitude.iter().enumerate() {
            println!("|{}> : {}", index_to_bin(i, self.n), amp);
        }
    }
}
