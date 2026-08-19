use crate::density_matrix::density_matrix::DensityMatrix;
use num_complex::Complex;
use rayon::prelude::*;

pub fn hgate(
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

    let mask = 1usize << target;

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

    let inv_sqrt = 1.0 / (2.0_f64).sqrt();

    /*
     * H = 1/sqrt(2) [ 1   1 ]
     *                 [ 1  -1 ]
     *
     * rho' = H rho H†
     *
     * H is real and Hermitian, therefore H† = H.
     */

    /*
     * Each output row is independent.
     *
     * dm.data      -> read-only
     * scratch      -> output
     *
     * Rayon gives every worker a disjoint output row.
     */

    scratch
        .par_chunks_mut(dimension)
        .enumerate()
        .for_each(|(row, result_row)| {
            let row_bit = (row & mask) != 0;

            let row_flipped = row ^ mask;

            let row_same_coeff = if row_bit {
                -inv_sqrt
            } else {
                inv_sqrt
            };

            let row_flip_coeff = inv_sqrt;

            for col in 0..dimension {
                let col_bit = (col & mask) != 0;

                let col_flipped = col ^ mask;

                let col_same_coeff = if col_bit {
                    -inv_sqrt
                } else {
                    inv_sqrt
                };

                let col_flip_coeff = inv_sqrt;

                /*
                 * rho'[row,col] =
                 *
                 * H[row,row]             * rho[row,col]             * H[col,col]
                 * + H[row,row_flipped]   * rho[row_flipped,col]     * H[col,col]
                 * + H[row,row]           * rho[row,col_flipped]     * H[col_flipped,col]
                 * + H[row,row_flipped]   * rho[row_flipped,col_flipped]
                 *                                      * H[col_flipped,col]
                 */

                let base = row * dimension + col;

                let source_row_flip = row_flipped * dimension + col;

                let source_col_flip = row * dimension + col_flipped;

                let source_both_flip =
                    row_flipped * dimension + col_flipped;

                result_row[col] =
                    dm.data[base]
                        * row_same_coeff
                        * col_same_coeff

                    + dm.data[source_row_flip]
                        * row_flip_coeff
                        * col_same_coeff

                    + dm.data[source_col_flip]
                        * row_same_coeff
                        * col_flip_coeff

                    + dm.data[source_both_flip]
                        * row_flip_coeff
                        * col_flip_coeff;
            }
        });

    /*
     * The scratch buffer now contains the new density matrix.
     * Swap it with the active matrix so that scratch can be reused
     * by the next gate.
     */
    std::mem::swap(&mut dm.data, scratch);
}