use crate::density_matrix::density_matrix::*;
use num_complex::Complex;

pub fn swap_gate(
    dm: &mut DensityMatrix,
    result: &mut Vec<Complex<f64>>,
    target: &[usize],
) {
    let size = dm.data.len();
    let dim = (size as f64).sqrt() as usize;

    result.fill(Complex::new(0.0, 0.0));

    for i in 0..size {
        let amp = dm.data[i];

        if amp == Complex::new(0.0, 0.0) {
            continue;
        }

        let row = i / dim;
        let col = i % dim;

        let mut new_row = row;
        let mut new_col = col;

        // Swap target bits in row
        let b1 = (new_row >> target[0]) & 1;
        let b2 = (new_row >> target[1]) & 1;

        if b1 != b2 {
            new_row ^= (1 << target[0]) | (1 << target[1]);
        }

        // Swap target bits in column
        let b1 = (new_col >> target[0]) & 1;
        let b2 = (new_col >> target[1]) & 1;

        if b1 != b2 {
            new_col ^= (1 << target[0]) | (1 << target[1]);
        }

        result[new_row * dim + new_col] += amp;
    }

    std::mem::swap(&mut dm.data, result);
}