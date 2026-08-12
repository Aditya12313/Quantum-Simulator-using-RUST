use crate::density_matrix::density_matrix::*;
use num_complex::Complex;

pub fn cnotgate(dm: &mut densitymatrix,control:&[usize],  result: &mut Vec<Complex<f64>>,target: usize) {
    let size=dm.data.len();
    let n=(size as f64).sqrt() as usize;
    let mut all_one = true;

       
    result.fill(Complex::new(0.0, 0.0));
    
    for i in 0..size {
        let amp = dm.data[i];
        let row=i/n;
        let col=i%n;
        let mut row_all_one = true;
        let mut col_all_one = true;

            for &c in control {
                if ((row >> c) & 1) == 0 {
                    row_all_one = false;
                }

                if ((col >> c) & 1) == 0 {
                    col_all_one = false;
                }
            }
          
            if amp == Complex::new(0.0, 0.0) {
            continue;
            }
       let mut new_row = row;
        let mut new_col = col;

        if row_all_one {
            new_row ^= 1 << target;
        }

        if col_all_one {
            new_col ^= 1 << target;
        }
        result[new_row * n + new_col] += amp;
    }
    std::mem::swap(&mut dm.data, result);
}