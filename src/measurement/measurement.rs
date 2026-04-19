use crate::representation::index_to_bin;
use crate::state_vector::statevector::StateVector;
use rand::Rng;
use std::fs::{File, create_dir_all};
use std::io;
use std::io::Write;
use std::process::Command;
pub fn measure(sv: &StateVector) -> usize {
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
    return size - 1;
}

pub fn measure_all(sv: &StateVector) {
    let n = sv.n;
    let mut input = String::new();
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
            let state = index_to_bin(i, n);
            println!("  \"{}\": {},", state, counts[i]);
        }
    }
    println!("}}");
    create_dir_all("data").unwrap(); // folder for csv

    let mut file = File::create("data/output.csv").unwrap();
    writeln!(file, "state,count").unwrap();

    for i in 0..size {
        if counts[i] > 0 {
            let state = index_to_bin(i, n);
            writeln!(file, "{},{}", state, counts[i]).unwrap();
        }
    }

     Command::new("py")
        .arg("plot.py")
        .current_dir(".")
        .output()
        .expect("Failed to run Python script");

}
