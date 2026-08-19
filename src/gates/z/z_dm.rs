use crate::density_matrix::density_matrix::DensityMatrix;
use rayon::prelude::*;

pub fn zgate(dm: &mut DensityMatrix, target: usize) {
    assert!(
        target < dm.n,
        "Target qubit {} is out of range for {} qubits",
        target,
        dm.n
    );

    let dimension = 1usize << dm.n;
    let mask = 1usize << target;

    /*
     * Z rho Z†
     *
     * Z is diagonal:
     *
     * |0> ->  |0>
     * |1> -> -|1>
     *
     * Therefore:
     *
     * rho[row, col] -> phase(row) * phase(col) * rho[row, col]
     *
     * No second matrix is required.
     */

    dm.data
        .par_chunks_mut(dimension)
        .enumerate()
        .for_each(|(row, row_data)| {
            let row_bit = (row & mask) != 0;

            for col in 0..dimension {
                let col_bit = (col & mask) != 0;

                if row_bit ^ col_bit {
                    row_data[col] = -row_data[col];
                }
            }
        });
}