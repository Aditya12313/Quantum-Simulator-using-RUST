use crate::state_vector::statevector::StateVector;
use num_complex::Complex;
use rayon::prelude::*;
use std::f64::consts::PI;

pub fn tgate(
    sv: &mut StateVector,
    result: &mut Vec<Complex<f64>>,
    target: usize,
) {
    let n = sv.n;

    assert!(
        target < n,
        "Target qubit {} is out of range for {} qubits",
        target,
        n
    );

    let size = 1usize
        .checked_shl(n as u32)
        .expect("Statevector size overflow");

    assert_eq!(
        sv.amplitude.len(),
        size,
        "Statevector length does not match number of qubits"
    );

    assert_eq!(
        result.len(),
        size,
        "Scratch buffer length does not match statevector size"
    );

    let theta = PI;
    let cos = (theta / 4.0).cos();
    let sin = (theta / 4.0).sin();

    let phase_one = Complex::new(cos, sin);
    let mask = 1usize << target;

    /*
     * T =
     *
     *     [ 1  0 ]
     *     [ 0  exp(i*pi/4) ]
     *
     * Therefore:
     *
     *     |0> -> |0>
     *     |1> -> exp(i*pi/4)|1>
     *
     * Each amplitude is independent.
     */

    result
        .par_iter_mut()
        .enumerate()
        .for_each(|(i, output)| {
            let amp = sv.amplitude[i];

            if (i & mask) == 0 {
                *output = amp;
            } else {
                *output = amp * phase_one;
            }
        });

    std::mem::swap(&mut sv.amplitude, result);
}