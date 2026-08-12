use crate::density_matrix::density_matrix::*;
use num_complex::Complex;

pub fn rxgate(dm: &mut densitymatrix,result: &mut Vec<Complex<f64>>, target: usize, theta: f64) {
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
        
        let row_flipped = row ^ (1 << target);
        let col_flipped = col ^ (1 << target);
        if row_bit == 0 && col_bit==0{
            let row_coeff:[Complex<f64>; 2]=[Complex::new(cos,0.0),Complex::new(0.0,-sin)];
            let col_coeff:[Complex<f64>; 2]=[Complex::new(cos,0.0),Complex::new(0.0,-sin)];
            result[row*n+col]+=amp*row_coeff[0]*col_coeff[0];
            result[row_flipped*n+col]+=amp*row_coeff[1]*col_coeff[0];
            result[row*n+col_flipped]+=amp*row_coeff[0]*col_coeff[1];
            result[row_flipped*n+col_flipped]+=amp*row_coeff[1]*col_coeff[1];
        } 
        else  if row_bit == 0 && col_bit==1{
            let row_coeff:[Complex<f64>; 2]=[Complex::new(cos,0.0),Complex::new(0.0,-sin)];
            let col_coeff:[Complex<f64>; 2]=[Complex::new(0.0,-sin),Complex::new(cos,0.0)];
            result[row*n+col]+=amp*row_coeff[0]*col_coeff[0];
            result[row_flipped*n+col]+=amp*row_coeff[1]*col_coeff[0];
            result[row*n+col_flipped]+=amp*row_coeff[0]*col_coeff[1];
            result[row_flipped*n+col_flipped]+=amp*row_coeff[1]*col_coeff[1];
            
        } 
        else  if row_bit == 1 && col_bit==0{
            let row_coeff:[Complex<f64>; 2]=[Complex::new(0.0,-sin),Complex::new(cos,0.0)];
            let col_coeff:[Complex<f64>; 2]=[Complex::new(cos,0.0),Complex::new(0.0,-sin)];
            result[row*n+col]+=amp*row_coeff[0]*col_coeff[0];
            result[row_flipped*n+col]+=amp*row_coeff[1]*col_coeff[0];
            result[row*n+col_flipped]+=amp*row_coeff[0]*col_coeff[1];
            result[row_flipped*n+col_flipped]+=amp*row_coeff[1]*col_coeff[1];
            
        } 
        else if row_bit == 1 && col_bit==1{
            let row_coeff:[Complex<f64>; 2]=[Complex::new(0.0,-sin),Complex::new(cos,0.0)];
            let col_coeff:[Complex<f64>; 2]=[Complex::new(0.0,-sin),Complex::new(cos,0.0)];
            result[row*n+col]+=amp*row_coeff[0]*col_coeff[0];
            result[row_flipped*n+col]+=amp*row_coeff[1]*col_coeff[0];
            result[row*n+col_flipped]+=amp*row_coeff[0]*col_coeff[1];
            result[row_flipped*n+col_flipped]+=amp*row_coeff[1]*col_coeff[1];
           
        } 
    }
    std::mem::swap(&mut dm.data, result);
}