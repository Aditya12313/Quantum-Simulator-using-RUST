use crate::density_matrix::density_matrix::DensityMatrix;
use num_complex::Complex;
use rayon::prelude::*;

pub fn rygate(
    dm: &mut DensityMatrix,
    scratch: &mut Vec<Complex<f64>>,
    target: usize,
    theta: f64,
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

    let c = (theta * 0.5).cos();
    let s = (theta * 0.5).sin();

    let c2 = c * c;
    let s2 = s * s;
    let cs = c * s;

    /*
     * RY(theta) =
     *
     *     [ c  -s ]
     *     [ s   c ]
     *
     * rho' = RY rho RY†
     *
     * Since RY is real:
     *
     *     RY† = RYᵀ
     *
     * Each output row can be calculated independently.
     *
     * dm.data -> read-only input
     * scratch -> output
     */

    scratch
        .par_chunks_mut(dimension)
        .enumerate()
        .for_each(|(row, output_row)| {
            let row0 = row & !mask;
            let row1 = row0 | mask;

            let input_row0 = row0 * dimension;
            let input_row1 = row1 * dimension;

            let row_bit = (row & mask) != 0;

            for col in 0..dimension {
                let col0 = col & !mask;
                let col1 = col0 | mask;

                let rho00 = dm.data[input_row0 + col0];
                let rho01 = dm.data[input_row0 + col1];
                let rho10 = dm.data[input_row1 + col0];
                let rho11 = dm.data[input_row1 + col1];

                let col_bit = (col & mask) != 0;

                let value = match (row_bit, col_bit) {
                    /*
                     * rho'00
                     *
                     * c² rho00
                     * + s² rho11
                     * - cs(rho01 + rho10)
                     */
                    (false, false) => {
                        rho00 * c2
                            + rho11 * s2
                            - (rho01 + rho10) * cs
                    }

                    /*
                     * rho'01
                     *
                     * c² rho01
                     * - s² rho10
                     * + cs(rho00 - rho11)
                     */
                    (false, true) => {
                        rho01 * c2
                            - rho10 * s2
                            + (rho00 - rho11) * cs
                    }

                    /*
                     * rho'10
                     *
                     * c² rho10
                     * - s² rho01
                     * + cs(rho00 - rho11)
                     */
                    (true, false) => {
                        rho10 * c2
                            - rho01 * s2
                            + (rho00 - rho11) * cs
                    }

                    /*
                     * rho'11
                     *
                     * s² rho00
                     * + c² rho11
                     * + cs(rho01 + rho10)
                     */
                    (true, true) => {
                        rho00 * s2
                            + rho11 * c2
                            + (rho01 + rho10) * cs
                    }
                };

                output_row[col] = value;
            }
        });

    /*
     * New density matrix becomes active.
     */
    std::mem::swap(&mut dm.data, scratch);
}