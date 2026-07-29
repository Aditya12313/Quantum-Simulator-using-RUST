use crate::state_vector::statevector::*;
use num_complex::Complex;
pub struct densitymatrix {
    pub n: usize,
    pub data: Vec<Complex<f64>>,
}
impl densitymatrix {
    fn to_fixed_binary(a: u32, b: usize) -> String {
        format!("{:0width$b}", a, width = b)
    }
    pub fn pure_state(sv: &StateVector) -> Self {
        let n = sv.n;
        let size = 1usize << n;
        let dmsize = size * size;
        let ket = sv.ket();
        let bra= sv.bra();
        let mut dm = vec![Complex::new(0.0, 0.0); dmsize];

        for i in 0..size {
            for j in 0..size {
                let idx = i * size + j;
                dm[idx] = ket.amplitude[i] * bra.amplitude[j];
            }
        }
        Self { n, data: dm }
    }
    pub fn maximally_mixed(n: usize) -> Self {
        let size = 1usize << n;
        let dmsize = size * size;
        let mut dm = vec![Complex::new(0.0, 0.0); dmsize];
        let val = 1.0 / size as f64;
        for i in 0..dmsize {
            if i % (size + 1) == 0 {
                dm[i] = Complex::new(val, 0.0);
            }
        }
        Self{n, data:dm}
    }
    pub fn partial_trace(dm: &densitymatrix, x: usize, q: usize) -> densitymatrix {
        let n = dm.data.len() >> 2;
        let mut new_dm = vec![Complex::new(0.0, 0.0); n];
        let dmsize = dm.data.len();
        for idx in 0..n {
            let mut binary :Vec<char>= Self::to_fixed_binary(idx as u32, (n as f64).log2() as usize).chars().collect();
            binary.reverse();
            let mut s = vec!['\0'; (dmsize as f64).log2() as usize];
            let mut t = vec!['\0'; (dmsize as f64).log2() as usize];
            let mut i = 0;
            let mut y = 0;

            for j in 0..s.len() {
                if j == x + y * q {
                    s[j] = '0';
                    y += 1;
                } else {
                    s[j] = binary[i];
                    i += 1;
                }
            }

            // Reverse s
            s.reverse();

            // Convert to String
            let s: String = s.into_iter().collect();
              i = 0;
              y = 0;

            for j in 0..t.len() {
                if j == x + y * q {
                    t[j] = '1';
                    y += 1;
                } else {
                    t[j] = binary[i];
                    i += 1;
                }
            }

            // Reverse t
            t.reverse();

            // Convert to String
            let t: String = t.into_iter().collect();
            let i1=usize::from_str_radix(&s, 2).unwrap();
            let i2=usize::from_str_radix(&t, 2).unwrap();

            new_dm[idx]=dm.data[i1]+dm.data[i2];
        }
        return densitymatrix{n:n, data:new_dm};
    }
    pub fn print_dm(dm:&densitymatrix){
        let n=dm.data.len();
        let plen=(n as f64).sqrt() as usize;
        let mut i=0;
        while i<n{
            for j in 0..plen{
                print!("{}",dm.data[i]);
                i+=1;
            }
            println!();
        }
    }
}
