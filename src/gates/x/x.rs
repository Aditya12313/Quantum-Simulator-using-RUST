use crate::state_vector::statevector::StateVector;
use num_complex::Complex;
use rayon::prelude::*;

pub fn xgate(
    sv: &mut StateVector,
    scratch: &mut Vec<Complex<f64>>,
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
        scratch.len(),
        size,
        "Scratch buffer length does not match statevector size"
    );

    let stride = 1usize << target;
    let block_size = stride << 1;

    const PARALLEL_THRESHOLD: usize = 1 << 12;

    /*
     * Sequential path for small statevectors.
     */
    if size < PARALLEL_THRESHOLD {
        for block_start in (0..size).step_by(block_size) {
            for offset in 0..stride {
                let i = block_start + offset;
                let j = i + stride;

                scratch[i] = sv.amplitude[j];
                scratch[j] = sv.amplitude[i];
            }
        }

        std::mem::swap(&mut sv.amplitude, scratch);

        return;
    }

    /*
     * Parallel path.
     *
     * Each block contains independent amplitude pairs:
     *
     *     lower[k] <-> upper[k]
     *
     * Input:
     *
     *     sv.amplitude
     *
     * Output:
     *
     *     scratch
     *
     * Since each worker receives a disjoint block of scratch,
     * there are no write conflicts.
     */
    sv.amplitude
        .par_chunks(block_size)
        .zip(scratch.par_chunks_mut(block_size))
        .for_each(|(input, output)| {
            let (lower_in, upper_in) =
                input.split_at(stride);

            let (lower_out, upper_out) =
                output.split_at_mut(stride);

            for k in 0..stride {
                let a = lower_in[k];
                let b = upper_in[k];

                lower_out[k] = b;
                upper_out[k] = a;
            }
        });

    /*
     * Make the transformed statevector active.
     */
    std::mem::swap(&mut sv.amplitude, scratch);
}