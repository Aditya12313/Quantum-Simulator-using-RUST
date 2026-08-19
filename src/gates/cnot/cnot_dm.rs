use crate::density_matrix::density_matrix::DensityMatrix;
use num_complex::Complex;
use rayon::prelude::*;

pub fn cnotgate(
    dm: &mut DensityMatrix,
    controls: &[usize],
    scratch: &mut Vec<Complex<f64>>,
    target: usize,
) {
    assert!(
        target < dm.n,
        "Target qubit {} is out of range for {} qubits",
        target,
        dm.n
    );

    assert!(
        !controls.is_empty(),
        "CNOT requires at least one control qubit"
    );

    for &control in controls {
        assert!(
            control < dm.n,
            "Control qubit {} is out of range for {} qubits",
            control,
            dm.n
        );

        assert!(
            control != target,
            "Control qubit {} cannot be the target qubit",
            control
        );
    }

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

    /*
     * CNOT is a permutation:
     *
     * rho' = U rho U†
     *
     * Since CNOT is self-inverse:
     *
     * source_row = CNOT(row)
     * source_col = CNOT(col)
     *
     * Therefore every output element has exactly
     * one source element.
     */

    scratch
        .par_chunks_mut(dimension)
        .enumerate()
        .for_each(|(row, result_row)| {
            /*
             * Determine whether all controls are active
             * for this row.
             */
            let row_controls_active = controls
                .iter()
                .all(|&control| (row & (1usize << control)) != 0);

            let source_row = if row_controls_active {
                row ^ mask
            } else {
                row
            };

            let source_start = source_row * dimension;

            for col in 0..dimension {
                /*
                 * Determine whether all controls are active
                 * for this column.
                 */
                let col_controls_active = controls
                    .iter()
                    .all(|&control| (col & (1usize << control)) != 0);

                let source_col = if col_controls_active {
                    col ^ mask
                } else {
                    col
                };

                result_row[col] = dm.data[source_start + source_col];
            }
        });

    /*
     * New density matrix becomes active state.
     *
     * Scratch is retained and reused by the next gate.
     */
    std::mem::swap(&mut dm.data, scratch);
}