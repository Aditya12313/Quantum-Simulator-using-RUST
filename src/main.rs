use std::io::{self, Write};
use std::process::Command;
use std::path::Path;

use quantum_sim::circuit::circuit::circuit_builder;

fn main() {
    println!("Choose any one of the following options:");
    println!();
    println!("1. To build an arbitrary circuit");
    println!("2. To run a Rust implementation");
    println!();

    print!("Enter your choice: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let option: usize = match input.trim().parse() {
        Ok(v) => v,
        Err(_) => {
            println!("Invalid choice.");
            return;
        }
    };

    match option {
        1 => {
            circuit_builder();
        }

        2 => {
            run_rust_file();
        }

        _ => {
            println!("Invalid choice. Please enter 1 or 2.");
        }
    }
}

fn run_rust_file() {
    print!("Enter Rust file name: ");
    io::stdout().flush().unwrap();

    let mut filename = String::new();
    io::stdin().read_line(&mut filename).unwrap();

    let filename = filename.trim();

    if filename.is_empty() {
        println!("No file name entered.");
        return;
    }

    // Automatically add .rs
    let filename = if filename.ends_with(".rs") {
        filename.to_string()
    } else {
        format!("{}.rs", filename)
    };

    // Project root = folder containing Cargo.toml
    let project_root = Path::new(env!("CARGO_MANIFEST_DIR"));

    // Automatically look inside src/algorithms
    let source_path = project_root
        .join("src")
        .join("algorithms")
        .join(&filename);

    println!();
    println!("Running Rust implementation: {}", filename);
    println!();

    // Check whether the file exists
    if !source_path.exists() {
        println!("ERROR: File '{}' does not exist.", filename);
        println!();
        println!("Expected location:");
        println!("{}", source_path.display());
        return;
    }

    println!("Building quantum_sim library...");

    let build_status = Command::new("cargo")
        .args(["build"])
        .current_dir(project_root)
        .status();

    match build_status {
        Ok(status) if status.success() => {
            println!("Library build successful.");
        }

        Ok(_) => {
            println!("Failed to build quantum_sim.");
            return;
        }

        Err(e) => {
            println!("Could not execute cargo: {}", e);
            return;
        }
    }

    // target/debug/deps
    let deps_dir = project_root
        .join("target")
        .join("debug")
        .join("deps");

    // Find quantum_sim library
    let mut quantum_lib = None;

    if let Ok(entries) = std::fs::read_dir(&deps_dir) {
        for entry in entries.flatten() {
            let path = entry.path();

            if let Some(name) = path.file_name() {
                let name = name.to_string_lossy();

                if name.starts_with("libquantum_sim")
                    && name.ends_with(".rlib")
                {
                    quantum_lib = Some(path);
                    break;
                }
            }
        }
    }

    let quantum_lib = match quantum_lib {
        Some(path) => path,
        None => {
            println!("Could not find compiled quantum_sim library.");
            return;
        }
    };

    let output_name = if cfg!(windows) {
        "rust_implementation.exe"
    } else {
        "rust_implementation"
    };

    println!();
    println!("Compiling {}...", filename);

    let mut rustc = Command::new("rustc");

    rustc
        .arg(&source_path)
        .arg("--edition=2021")
        .arg("-L")
        .arg(&deps_dir);

    // Link quantum_sim
    rustc.arg("--extern");
    rustc.arg(format!(
        "quantum_sim={}",
        quantum_lib.to_string_lossy()
    ));

    // Find Rayon
    // Find Rayon
let mut rayon_lib = None;

if let Ok(entries) = std::fs::read_dir(&deps_dir) {
    for entry in entries.flatten() {
        let path = entry.path();

        if let Some(name) = path.file_name() {
            let name = name.to_string_lossy();

            if name.starts_with("librayon-")
                && name.ends_with(".rlib")
            {
                rayon_lib = Some(path);
                break;
            }
        }
    }
}

if let Some(path) = rayon_lib {
    rustc.arg("--extern");
    rustc.arg(format!(
        "rayon={}",
        path.to_string_lossy()
    ));
}


// Find num_complex
let mut num_complex_lib = None;

if let Ok(entries) = std::fs::read_dir(&deps_dir) {
    for entry in entries.flatten() {
        let path = entry.path();

        if let Some(name) = path.file_name() {
            let name = name.to_string_lossy();

            if name.starts_with("libnum_complex-")
                && name.ends_with(".rlib")
            {
                num_complex_lib = Some(path);
                break;
            }
        }
    }
}

if let Some(path) = num_complex_lib {
    rustc.arg("--extern");
    rustc.arg(format!(
        "num_complex={}",
        path.to_string_lossy()
    ));
}


// Output executable
rustc.arg("-o").arg(&output_name);
    let status = rustc.status();

    match status {
        Ok(status) if status.success() => {
            println!();
            println!("Compilation successful.");
            println!();
        }

        Ok(_) => {
            println!();
            println!("Compilation failed.");
            return;
        }

        Err(e) => {
            println!("Failed to execute rustc: {}", e);
            return;
        }
    }

    println!("Executing {}", filename);
println!();

let execution = if cfg!(windows) {
    Command::new("cmd")
        .args(["/C"])
        .arg(&output_name)
        .current_dir(project_root)
        .status()
} else {
    Command::new(&output_name)
        .current_dir(project_root)
        .status()
};

match execution {
    Ok(status) => {
        println!();

        if status.success() {
            println!("Rust implementation completed successfully.");
        } else {
            println!("Rust implementation exited with an error.");
        }
    }

    Err(e) => {
        println!("Could not execute compiled program: {}", e);
    }
}
}