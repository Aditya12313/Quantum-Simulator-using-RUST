use crate::state_vector::statevector::StateVector;
use std::io;
use rand::Rng;

pub fn measure(sv: &StateVector)->usize {
    let n = sv.n;
    let size = 1 << n;
    let mut ans: f64 = 0.0;
    let r: f64 = rand::thread_rng().r#gen();
    for i in 0..size {
        let amp = sv.amplitude[i];
        ans += (amp.norm_sqr());
        if r < ans {
          return i;
        }
    }
    return size-1;
   
}

pub fn measure_all(sv: &StateVector){
    let n=sv.n;
     let mut input=String::new();
    println!("Enter number of shots:");
    io::stdin().read_line(&mut input).unwrap();
    let shots: usize = input.trim().parse().unwrap_or(1024);

    let size = 1 << n;
    let mut counts = vec![0; size];

    for _ in 0..shots {
        let res = measure(&sv);
        counts[res] += 1;
    }

    println!("{{");
    for i in 0..size {
        if counts[i] > 0 {
            let state = format!("{:0width$b}", i, width = n);
            println!("  \"{}\": {},", state, counts[i]);
        }
    }
    println!("}}");
}
