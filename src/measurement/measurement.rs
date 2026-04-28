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
pub fn save_and_plot(counts: &Vec<usize>, filename: &str) {
    create_dir_all("data").unwrap();

    let path = format!("data/{}.csv", filename);
    let mut file = File::create(&path).unwrap();

    writeln!(file, "state,count").unwrap();

    // Works for ANY case (GHZ, Grover, Teleportation)
    for (i, c) in counts.iter().enumerate() {
        if *c > 0 {
            writeln!(file, "{},{}", i, c).unwrap();
        }
    }

    println!("CSV saved to {}", path);

    // Call Python with filename
    let output = Command::new("py")
        .arg("plot.py")
        .arg(filename)   // 🔥 IMPORTANT
        .current_dir(".")
        .output()
        .expect("Failed to run Python script");

    println!("Python stdout:\n{}", String::from_utf8_lossy(&output.stdout));
    println!("Python stderr:\n{}", String::from_utf8_lossy(&output.stderr));
}
pub fn sample_counts(sv: &StateVector, shots: usize) -> Vec<usize> {
    let n = sv.n;
    let size = 1 << n;

    let mut counts = vec![0usize; size];

    for _ in 0..shots {
        let res = measure(sv);
        counts[res] += 1;
    }

    counts
}
pub fn measure_all(sv: &StateVector) {
     let n = sv.n;

    let mut input = String::new();
    println!("Enter number of shots:");
    io::stdin().read_line(&mut input).unwrap();
    let shots: usize = input.trim().parse().unwrap_or(1024);

    let counts = sample_counts(sv, shots);
    let size = 1 << n;

    println!("{{");
    for i in 0..size {
        if counts[i] > 0 {
            let state = index_to_bin(i, n);
            println!("  \"{}\": {},", state, counts[i]);
        }
    }
    println!("}}");


    save_and_plot(&counts, "output");

}
