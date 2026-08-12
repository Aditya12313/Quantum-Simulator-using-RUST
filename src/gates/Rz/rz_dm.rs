use crate::density_matrix::density_matrix::*;
use num_complex::Complex;

pub fn rzgate(dm: &mut densitymatrix,result: &mut Vec<Complex<f64>>, target: usize, theta: f64) {
    let size=dm.data.len();
    let n=(size as f64).sqrt() as usize;
    let cos = (theta / 2.0).cos();
    let sin = (theta / 2.0).sin();
     result.fill(Complex::new(0.0, 0.0));
    for i in 0..size {
        let amp = dm.data[i];

        if amp == Complex::new(0.0, 0.0) {
            continue;
        }
        let row=i/n;
        let col=i%n;
        let row_bit = (row >> target) & 1;
        let col_bit = (col>>target) & 1;
        let z = Complex::new(0.0, -theta / 2.0);
        let phase1 = z.exp();
        let y = Complex::new(0.0, theta / 2.0);
        let phase2 = y.exp();
       let row_phase = if row_bit==0 {z.exp()} else {y.exp()};
       let col_phase = if col_bit==0 {y.exp()} else {z.exp()};
       result[row*n+col]+=amp*row_phase*col_phase;
    }
    std::mem::swap(&mut dm.data, result);
}