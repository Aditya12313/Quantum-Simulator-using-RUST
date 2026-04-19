use crate::representation::index_to_bin;
use crate::state_vector::statevector::StateVector;
use num_complex::Complex;

pub fn cswap_gate(sv: &mut StateVector, control: usize, target: &[usize]) {
    let n = sv.n;
    let size: usize = 1 << n;
    let mut result = vec![Complex::new(0.0, 0.0); size];
    for i in 0..size {
        let amp = sv.amplitude[i];

        let control_bit = (i >> control) & 1;
        if control_bit == 1 {
            let s = index_to_bin(i, n);
            let mut chars: Vec<char> = s.chars().collect();
            let pos1 = n - 1 - target[0];
            let pos2 = n - 1 - target[1];
            chars.swap(pos1, pos2);
            let swapped_str: String = chars.into_iter().collect();
            let swapped = usize::from_str_radix(&swapped_str, 2).unwrap();
            result[swapped] += amp;
        } else {
            result[i] += amp;
        }
    }
    sv.amplitude = result;
}
