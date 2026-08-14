use crate::state_vector::statevector::StateVector;
use rayon::prelude::*;

pub fn zgate(sv: &mut StateVector, target: usize) {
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

    let mask = 1usize << target;

    assert_eq!(
        sv.amplitude.len(),
        size,
        "Statevector length does not match number of qubits"
    );

    const PARALLEL_THRESHOLD: usize = 1 << 12;

    /*
     * Sequential execution for small statevectors.
     */
    if size < PARALLEL_THRESHOLD {
        for i in 0..size {
            if (i & mask) != 0 {
                sv.amplitude[i] = -sv.amplitude[i];
            }
        }

        return;
    }

    /*
     * Parallel execution.
     *
     * Z = |0><0| - |1><1|
     *
     * Therefore:
     *
     *     |0> ->  |0>
     *     |1> -> -|1>
     *
     * Every amplitude is independent, so each
     * Rayon worker can safely modify its own elements.
     */
    sv.amplitude
        .par_iter_mut()
        .enumerate()
        .for_each(|(i, amplitude)| {
            if (i & mask) != 0 {
                *amplitude = -*amplitude;
            }
        });
}