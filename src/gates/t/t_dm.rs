use crate::density_matrix::density_matrix::*;
use num_complex::Complex;
use std::f64::consts::PI;
use rayon::prelude::*;

pub fn tgate(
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

    let theta = PI;
    let half_phase = theta / 4.0;

    let cos = half_phase.cos();
    let sin = half_phase.sin();

    let phase_one = Complex::new(cos, sin);
    let phase_one_dagger = Complex::new(cos, -sin);
    let one = Complex::new(1.0, 0.0);

    /*
     * T = diag(1, exp(i*pi/4))
     *
     * rho' = T rho T†
     *
     * Since T is diagonal:
     *
     * rho'[row,col]
     *     = T[row,row]
     *       * rho[row,col]
     *       * T†[col,col]
     *
     * Every output element is independent.
     */

    let input = &dm.data;
    let mask = 1usize << target;

    result
        .par_chunks_mut(dimension)
        .enumerate()
        .for_each(|(row, output_row)| {
            let row_bit = (row & mask) != 0;

            let row_phase = if row_bit {
                phase_one
            } else {
                one
            };

            let input_start = row * dimension;

            for col in 0..dimension {
                let col_bit = (col & mask) != 0;

                let col_phase = if col_bit {
                    phase_one_dagger
                } else {
                    one
                };

                output_row[col] =
                    input[input_start + col] * row_phase * col_phase;
            }
        });

    std::mem::swap(&mut dm.data, result);
}