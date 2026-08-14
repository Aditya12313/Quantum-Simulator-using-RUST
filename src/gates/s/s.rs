use crate::state_vector::statevector::StateVector;
use num_complex::Complex;
use rayon::prelude::*;

pub fn sgate(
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

    let i_phase = Complex::new(0.0, 1.0);
    let mask = 1usize << target;

    /*
     * S =
     *
     *     [ 1  0 ]
     *     [ 0  i ]
     *
     * Therefore:
     *
     *     |0> -> |0>
     *     |1> -> i|1>
     *
     * Every amplitude is independent.
     *
     * The statevector is read from sv.amplitude,
     * while each Rayon worker writes to a
     * disjoint portion of result.
     */

    result
        .par_iter_mut()
        .enumerate()
        .for_each(|(i, output)| {
            let amp = sv.amplitude[i];

            if (i & mask) == 0 {
                *output = amp;
            } else {
                *output = amp * i_phase;
            }
        });

    /*
     * Make the transformed statevector active.
     */
    std::mem::swap(&mut sv.amplitude, result);
}