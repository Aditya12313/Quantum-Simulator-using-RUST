use crate::density_matrix::density_matrix::DensityMatrix;
use num_complex::Complex;
use rayon::prelude::*;

pub fn rzgate(dm: &mut DensityMatrix, target: usize, theta: f64) {
    assert!(
        target < dm.n,
        "Target qubit {} is out of range for {} qubits",
        target,
        dm.n
    );

    let dimension = 1usize << dm.n;
    let mask = 1usize << target;

    let half_theta = theta * 0.5;

    /*
     * RZ(theta) =
     *
     * [ exp(-iθ/2)      0      ]
     * [      0      exp(+iθ/2) ]
     *
     * rho' = RZ rho RZ†
     *
     * Because RZ is diagonal, every density-matrix
     * element is transformed independently.
     */

    let phase0 = Complex::new(0.0, -half_theta).exp();
    let phase1 = Complex::new(0.0, half_theta).exp();

    /*
     * For rho[row, col]:
     *
     * row phase:
     *     bit 0 -> exp(-iθ/2)
     *     bit 1 -> exp(+iθ/2)
     *
     * column phase from RZ†:
     *     bit 0 -> exp(+iθ/2)
     *     bit 1 -> exp(-iθ/2)
     */

    dm.data
        .par_chunks_mut(dimension)
        .enumerate()
        .for_each(|(row, row_data)| {
            let row_bit = (row & mask) != 0;

            let row_phase = if row_bit {
                phase1
            } else {
                phase0
            };

            for col in 0..dimension {
                let col_bit = (col & mask) != 0;

                let col_phase = if col_bit {
                    phase0
                } else {
                    phase1
                };

                row_data[col] *= row_phase * col_phase;
            }
        });
}