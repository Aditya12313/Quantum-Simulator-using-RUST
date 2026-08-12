use crate::density_matrix::density_matrix::*;
use num_complex::Complex;
use std::f64::consts::PI; 
pub fn tgate(dm: &mut densitymatrix,result: &mut Vec<Complex<f64>>, target: usize) {
    let size=dm.data.len();
    let n=(size as f64).sqrt() as usize;

    result.fill(Complex::new(0.0, 0.0));
    let theta=PI;
    let cos=(theta/4.0).cos();
    let sin=(theta/4.0).sin();
    for i in 0..size {
        let amp = dm.data[i];

        if amp == Complex::new(0.0, 0.0) {
            continue;
        }
        let row=i/n;
        let col=i%n;
        let row_bit = (row >> target) & 1;
        let col_bit = (col>>target) & 1;
      let row_phase = if row_bit == 0 { Complex::new(1.0,0.0) } else { Complex::new(cos,sin) };
      let col_phase = if col_bit == 0 { Complex::new(1.0,0.0) } else { Complex::new(cos,-sin) };
      result[row*n+col] += amp*row_phase*col_phase
    }
    std::mem::swap(&mut dm.data, result);
}