use crate::density_matrix::density_matrix::*;
use num_complex::Complex;

pub fn czgate(dm: &mut densitymatrix,control:usize, result: &mut Vec<Complex<f64>>, target: usize) {
    let size=dm.data.len();
    let n=(size as f64).sqrt() as usize;
     result.fill(Complex::new(0.0, 0.0));
    let mut all_one = true;
    for i in 0..size {
        let amp = dm.data[i];
        let row=i/n;
        let col=i%n;
        let mut row_all_one = true;
        let mut col_all_one = true;

            {
                if ((row >> control) & 1) == 0 {
                    row_all_one = false;
                }

                if ((col >> control) & 1) == 0 {
                    col_all_one = false;
                }
            }
           
            if amp == Complex::new(0.0, 0.0) { continue; }
            let row_bit = (row >> target) & 1;
             let col_bit = (col>>target) & 1;
             let mut row_phase=1.0;
             let mut col_phase=1.0;
             if row_all_one{
                 row_phase = if row_bit == 0 { 1.0 } else { -1.0 };
             }
             if col_all_one{
                 col_phase = if col_bit == 0 { 1.0 } else { -1.0 };
             }
             result[row*n+col]+=amp*row_phase*col_phase;
    }
     std::mem::swap(&mut dm.data, result);
}