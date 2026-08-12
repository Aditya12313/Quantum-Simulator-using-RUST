use crate::density_matrix::density_matrix::*;
use num_complex::Complex;

pub fn xgate(dm: &mut densitymatrix, result: &mut Vec<Complex<f64>>, target:usize){
    let size=dm.data.len();
    let n=(size as f64).sqrt() as usize;
    result.fill(Complex::new(0.0, 0.0));
    
    for i in 0..size {
        let amp = dm.data[i];

        if amp == Complex::new(0.0, 0.0) {
            continue;
        }
        let row=i/n;
        let col=i%n;
         let new_row = row ^ (1 << target);
        let new_col = col ^ (1 << target);

        result[new_row * n + new_col] += amp;
    }
    std::mem::swap(&mut dm.data, result);
}