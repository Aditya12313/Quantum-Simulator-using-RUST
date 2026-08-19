use crate::state_vector::statevector::StateVector;
use num_complex::Complex;
use rayon::prelude::*;

pub fn cnotgate(
    sv: &mut StateVector,
    controls: &[usize],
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

    assert!(
        !controls.is_empty(),
        "CNOT requires at least one control qubit"
    );

    let mut control_mask = 0usize;

    for &control in controls {
        assert!(
            control < n,
            "Control qubit {} is out of range for {} qubits",
            control,
            n
        );

        assert!(
            control != target,
            "Control qubit {} cannot be the target qubit",
            control
        );

        control_mask |= 1usize << control;
    }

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

    // --------------------------------------------------------
    // Sequential execution
    // --------------------------------------------------------
    if size < PARALLEL_THRESHOLD {
        for block_start in (0..size).step_by(block_size) {
            for offset in 0..stride {
                let i = block_start + offset;
                let j = i + stride;

                if (i & control_mask) == control_mask {
                    scratch[i] = sv.amplitude[j];
                    scratch[j] = sv.amplitude[i];
                } else {
                    scratch[i] = sv.amplitude[i];
                    scratch[j] = sv.amplitude[j];
                }
            }
        }

        std::mem::swap(&mut sv.amplitude, scratch);

        return;
    }

    // --------------------------------------------------------
    // Parallel execution
    //
    // Each Rayon worker receives one complete CNOT block.
    // It reads from sv.amplitude and writes only to its
    // corresponding region of scratch.
    // --------------------------------------------------------
    sv.amplitude
        .par_chunks(block_size)
        .zip(scratch.par_chunks_mut(block_size))
        .enumerate()
        .for_each(|(block_index, (input, output))| {
            let block_start = block_index * block_size;

            let (lower_in, upper_in) = input.split_at(stride);
            let (lower_out, upper_out) = output.split_at_mut(stride);

            for k in 0..stride {
                let global_index = block_start + k;

                if (global_index & control_mask) == control_mask {
                    upper_out[k] = lower_in[k];
                    lower_out[k] = upper_in[k];
                } else {
                    lower_out[k] = lower_in[k];
                    upper_out[k] = upper_in[k];
                }
            }
        });

    // New state becomes active statevector.
    std::mem::swap(&mut sv.amplitude, scratch);
}