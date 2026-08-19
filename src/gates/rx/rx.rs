use crate::state_vector::statevector::StateVector;
use num_complex::Complex;
use rayon::prelude::*;

pub fn rxgate(
    sv: &mut StateVector,
    scratch: &mut Vec<Complex<f64>>,
    target: usize,
    theta: f64,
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

    let cos = (theta * 0.5).cos();
    let sin = (theta * 0.5).sin();

    // -i sin(theta/2)
    let minus_i_sin = Complex::new(0.0, -sin);

    const PARALLEL_THRESHOLD: usize = 1 << 12;

    /*
     * Sequential execution for small statevectors.
     */
    if size < PARALLEL_THRESHOLD {
        for block_start in (0..size).step_by(block_size) {
            for offset in 0..stride {
                let i = block_start + offset;
                let j = i + stride;

                let a = sv.amplitude[i];
                let b = sv.amplitude[j];

                scratch[i] =
                    a * cos + b * minus_i_sin;

                scratch[j] =
                    a * minus_i_sin + b * cos;
            }
        }

        std::mem::swap(&mut sv.amplitude, scratch);

        return;
    }

    /*
     * Parallel execution.
     *
     * Each Rayon worker receives:
     *
     *     input block  -> sv.amplitude
     *     output block -> scratch
     *
     * Every pair (a,b) is independent.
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

                lower_out[k] =
                    a * cos + b * minus_i_sin;

                upper_out[k] =
                    a * minus_i_sin + b * cos;
            }
        });

    /*
     * New state becomes the active statevector.
     */
    std::mem::swap(&mut sv.amplitude, scratch);
}