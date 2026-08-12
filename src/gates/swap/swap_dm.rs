use crate::density_matrix::density_matrix::*;
use num_complex::Complex;

pub fn swap_gate(dm: &mut densitymatrix, result: &mut Vec<Complex<f64>>, target: &[usize]) {
    let size = dm.data.len();
    let n = (size as f64).sqrt() as usize;

    result.fill(Complex::new(0.0, 0.0));

    for i in 0..size {
        let amp = dm.data[i];

        if amp == Complex::new(0.0, 0.0) {
            continue;
        }

        let row = i / n;
        let col = i % n;

        let mut new_row = row;
        let mut new_col = col;

        // Swap bits in the row index
        let r1 = (new_row >> target[0]) & 1;
        let r2 = (new_row >> target[1]) & 1;

        if r1 != r2 {
            new_row ^= (1 << target[0]) | (1 << target[1]);
        }

        // Swap bits in the column index
        let c1 = (new_col >> target[0]) & 1;
        let c2 = (new_col >> target[1]) & 1;

        if c1 != c2 {
            new_col ^= (1 << target[0]) | (1 << target[1]);
        }

        result[new_row * n + new_col] += amp;
    }

    std::mem::swap(&mut dm.data, result);
}
