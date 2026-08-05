use crate::density_matrix::density_matrix::*;
use num_complex::Complex;

pub fn zgate(dm: &mut densitymatrix, target: usize) {
    let size=dm.data.len();
    let n=(size as f64).sqrt() as usize;

    let mut result = vec![Complex::new(0.0, 0.0); size];
    
    for i in 0..size {
        let amp = dm.data[i];

        if amp == Complex::new(0.0, 0.0) {
            continue;
        }
        let row=i/n;
        let col=i%n;
        let row_bit = (row >> target) & 1;
        let col_bit = (col>>target) & 1;
      let row_phase = if row_bit == 0 { 1.0 } else { -1.0 };
      let col_phase = if col_bit == 0 { 1.0 } else { -1.0 };
      result[row*n+col] += amp*row_phase*col_phase
    }
    dm.data = result;
}