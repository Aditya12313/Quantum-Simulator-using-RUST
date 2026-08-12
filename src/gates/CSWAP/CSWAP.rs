use crate::state_vector::statevector::StateVector;
use num_complex::Complex;

pub fn cswap_gate(sv: &mut StateVector, result: &mut Vec<Complex<f64>>, control: usize, target: &[usize]) {
    let n = sv.n;
    let size: usize = 1 << n;
    result.fill(Complex::new(0.0, 0.0));

    for i in 0..size {
        let amp = sv.amplitude[i];

        let control_bit = (i >> control) & 1;
        if control_bit == 1 {
            let bit1 = (i >> target[0]) & 1;
            let bit2 = (i >> target[1]) & 1;
            let swapped = if bit1 != bit2 {
                i ^ ((1 << target[0]) | (1 << target[1]))
            } else {
                i
            };
            result[swapped] += amp;
        } else {
            result[i] += amp;
        }
    }

    std::mem::swap(&mut sv.amplitude, result);
}
#[cfg(test)]
mod tests {
    use super::cswap_gate;
    use crate::state_vector::statevector::StateVector;

    #[test]
    fn cswap_swaps_110_when_control_is_msb() {
        let mut sv = StateVector::from_basis_states(3, vec![6]); // |110>
        let mut scratch = vec![num_complex::Complex::new(0.0, 0.0); sv.amplitude.len()];

        cswap_gate(&mut sv, &mut scratch, 2, &[1, 0]);

        assert_eq!(sv.amplitude[6].re, 0.0);
        assert_eq!(sv.amplitude[5].re, 1.0); // |101>
    }

    #[test]
    fn cswap_does_not_swap_when_control_is_zero() {
        let mut sv = StateVector::from_basis_states(3, vec![6]); // |110>, q0 = 0
        let mut scratch = vec![num_complex::Complex::new(0.0, 0.0); sv.amplitude.len()];

        cswap_gate(&mut sv, &mut scratch, 0, &[1, 2]);

        assert_eq!(sv.amplitude[6].re, 1.0);
    }
}
