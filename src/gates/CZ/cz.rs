use crate::state_vector::statevector::StateVector;
use num_complex::Complex;
use rayon::prelude::*;

pub fn czgate(
    sv: &mut StateVector,
    control: usize,
    scratch: &mut Vec<Complex<f64>>,
    target: usize,
) {
    let n = sv.n;

    assert!(
        control < n,
        "Control qubit {} is out of range for {} qubits",
        control,
        n
    );

    assert!(
        target < n,
        "Target qubit {} is out of range for {} qubits",
        target,
        n
    );

    assert!(
        control != target,
        "Control and target qubits must be different"
    );

    let size = 1usize
        .checked_shl(n as u32)
        .expect("Statevector size overflow");

    let control_mask = 1usize << control;
    let target_mask = 1usize << target;

    let active_mask = control_mask | target_mask;

    assert_eq!(
        sv.amplitude.len(),
        size,
        "Statevector length does not match number of qubits"
    );

    assert_eq!(
        scratch.len(),
        size,
        "Scratch buffer length does not match statevector size"
    );

    const PARALLEL_THRESHOLD: usize = 1 << 12;

    /*
     * Sequential execution for small statevectors.
     */
    if size < PARALLEL_THRESHOLD {
        for i in 0..size {
            if (i & active_mask) == active_mask {
                scratch[i] = -sv.amplitude[i];
            } else {
                scratch[i] = sv.amplitude[i];
            }
        }

        std::mem::swap(&mut sv.amplitude, scratch);

        return;
    }

    /*
     * Parallel execution.
     *
     * Every amplitude is independent.
     *
     * Each worker reads from the old statevector and
     * writes to a disjoint region of scratch.
     */
    sv.amplitude
        .par_iter()
        .zip(scratch.par_iter_mut())
        .enumerate()
        .for_each(|(i, (input, output))| {
            if (i & active_mask) == active_mask {
                *output = -*input;
            } else {
                *output = *input;
            }
        });

    /*
     * Make the newly computed state active.
     */
    std::mem::swap(&mut sv.amplitude, scratch);
}