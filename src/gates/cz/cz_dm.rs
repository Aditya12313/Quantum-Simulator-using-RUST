use crate::density_matrix::density_matrix::DensityMatrix;
use num_complex::Complex;
use rayon::prelude::*;

pub fn czgate(
    dm: &mut DensityMatrix,
    control: usize,
    scratch: &mut Vec<Complex<f64>>,
    target: usize,
) {
    assert!(
        control < dm.n,
        "Control qubit {} is out of range for {} qubits",
        control,
        dm.n
    );

    assert!(
        target < dm.n,
        "Target qubit {} is out of range for {} qubits",
        target,
        dm.n
    );

    assert!(
        control != target,
        "CZ control and target qubits must be different"
    );

    let dimension = 1usize
        .checked_shl(dm.n as u32)
        .expect("Density matrix dimension overflow");

    let control_mask = 1usize << control;
    let target_mask = 1usize << target;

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

    /*
     * CZ = diag(1, 1, 1, -1)
     *
     * rho' = CZ rho CZ†
     *
     * Since CZ is diagonal and Hermitian:
     *
     * CZ† = CZ
     *
     * Therefore:
     *
     * rho'[row, col] =
     *     phase(row) * rho[row, col] * phase(col)
     */

    scratch
        .par_chunks_mut(dimension)
        .enumerate()
        .for_each(|(row, result_row)| {
            /*
             * Determine the phase associated with this row.
             *
             * CZ gives -1 only when both control and
             * target bits are 1.
             */
            let row_active =
                (row & control_mask) != 0 &&
                (row & target_mask) != 0;

            let row_phase = if row_active {
                -1.0
            } else {
                1.0
            };

            for col in 0..dimension {
                let col_active =
                    (col & control_mask) != 0 &&
                    (col & target_mask) != 0;

                let col_phase = if col_active {
                    -1.0
                } else {
                    1.0
                };

                let index = row * dimension + col;

                result_row[col] =
                    dm.data[index] * row_phase * col_phase;
            }
        });

    /*
     * The scratch buffer now contains the transformed
     * density matrix.
     */
    std::mem::swap(&mut dm.data, scratch);
}