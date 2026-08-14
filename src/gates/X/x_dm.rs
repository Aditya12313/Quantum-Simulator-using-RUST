use crate::density_matrix::density_matrix::DensityMatrix;
use num_complex::Complex;
use rayon::prelude::*;

pub fn xgate(
    dm: &mut DensityMatrix,
    scratch: &mut Vec<Complex<f64>>,
    target: usize,
) {
    assert!(
        target < dm.n,
        "Target qubit {} is out of range for {} qubits",
        target,
        dm.n
    );

    let dimension = 1usize
        .checked_shl(dm.n as u32)
        .expect("Density matrix dimension overflow");

    assert_eq!(
        dm.data.len(),
        dimension * dimension,
        "Density matrix size does not match number of qubits"
    );

    assert_eq!(
        scratch.len(),
        dm.data.len(),
        "Scratch buffer size does not match density matrix size"
    );

    let mask = 1usize << target;

    /*
     * X rho X†
     *
     * X is self-inverse, so:
     *
     *     rho'[row, col]
     *         = rho[row ^ mask, col ^ mask]
     *
     * Each output row is independent.
     *
     * dm.data -> input
     * scratch -> output
     */

    scratch
        .par_chunks_mut(dimension)
        .enumerate()
        .for_each(|(row, output_row)| {
            let input_row = row ^ mask;
            let input_start = input_row * dimension;

            for col in 0..dimension {
                let input_col = col ^ mask;

                output_row[col] =
                    dm.data[input_start + input_col];
            }
        });

    /*
     * Make the transformed density matrix active.
     */
    std::mem::swap(&mut dm.data, scratch);
}