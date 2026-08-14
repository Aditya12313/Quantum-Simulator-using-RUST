use crate::density_matrix::density_matrix::DensityMatrix;
use num_complex::Complex;
use rayon::prelude::*;

pub fn ygate(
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
        dimension * dimension,
        "Scratch buffer size does not match density matrix"
    );

    /*
     * rho' = Y rho Y†
     *
     * Y =
     *
     *     [ 0  -i ]
     *     [ i   0 ]
     *
     * Y† = Y
     *
     * For every output element:
     *
     *     rho'[row, col]
     *
     * the corresponding input element is:
     *
     *     rho[row ^ mask, col ^ mask]
     *
     * The phase is:
     *
     *     +1  if row_bit == col_bit
     *     -1  otherwise
     *
     * Every output row is independent.
     */

    dm.data
        .par_chunks(dimension)
        .zip(scratch.par_chunks_mut(dimension))
        .enumerate()
        .for_each(|(row, (_input_row, output_row))| {
            let input_row_index = row ^ mask;

            let row_bit = (row >> target) & 1;

            for col in 0..dimension {
                let input_col = col ^ mask;

                let col_bit = (col >> target) & 1;

                let sign = if row_bit == col_bit {
                    1.0
                } else {
                    -1.0
                };

                output_row[col] =
                    dm.data[input_row_index * dimension + input_col] * sign;
            }
        });

    std::mem::swap(&mut dm.data, scratch);
}
