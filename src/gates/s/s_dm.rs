use crate::density_matrix::density_matrix::*;
use num_complex::Complex;
use rayon::prelude::*;

pub fn sgate(
    dm: &mut DensityMatrix,
    result: &mut Vec<Complex<f64>>,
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
        result.len(),
        dimension * dimension,
        "Scratch buffer size does not match density matrix"
    );

    let one = Complex::new(1.0, 0.0);
    let i = Complex::new(0.0, 1.0);
    let minus_i = Complex::new(0.0, -1.0);

    /*
     * S = [ 1  0 ]
     *     [ 0  i ]
     *
     * S† = [ 1   0 ]
     *       [ 0  -i ]
     *
     * rho' = S rho S†
     *
     * Therefore:
     *
     *     rho'[row,col]
     *       = S[row,row]
     *         * rho[row,col]
     *         * S†[col,col]
     *
     * Each matrix element is independent.
     *
     * The original density matrix is read-only,
     * while each Rayon worker writes to a
     * disjoint portion of `result`.
     */

    let input = &dm.data;

    result
        .par_chunks_mut(dimension)
        .enumerate()
        .for_each(|(row, output_row)| {
            let row_bit = (row >> target) & 1;

            let row_phase = if row_bit == 0 {
                one
            } else {
                i
            };

            let input_start = row * dimension;

            for col in 0..dimension {
                let col_bit = (col >> target) & 1;

                let col_phase = if col_bit == 0 {
                    one
                } else {
                    minus_i
                };

                output_row[col] =
                    input[input_start + col] * row_phase * col_phase;
            }
        });

    /*
     * Make the transformed density matrix active.
     */
    std::mem::swap(&mut dm.data, result);
}