use crate::backend::backend::Backend;
use crate::density_matrix::density_matrix::DensityMatrix;
use crate::execution::execution::execute;
use crate::ir::hir::{HirGate, HirMeasure, HirOp};
use crate::ir::ir::{IROp, IR};
use crate::measurement::measurement_sv::sample_counts;
use crate::representation::index_to_bin;
use crate::state_vector::statevector::StateVector;
use num_complex::Complex;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize)]
pub struct AmplitudeEntry {
    pub state: String,
    pub index: usize,
    pub real: f64,
    pub imag: f64,
    pub probability: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct StateVectorSimResult {
    pub num_qubits: usize,
    pub amplitudes: Vec<AmplitudeEntry>,
    pub counts: Option<BTreeMap<String, usize>>,
    pub shots: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct DensityMatrixSimResult {
    pub num_qubits: usize,
    pub dimension: usize,
    pub traced_qubit: Option<usize>,
    pub matrix_real: Vec<Vec<f64>>,
    pub matrix_imag: Vec<Vec<f64>>,
}

pub fn ir_to_hir_ops(ir: &IR) -> Vec<HirOp> {
    ir.ops
        .iter()
        .map(|op| match op {
            IROp::Gate {
                kind,
                targets,
                controls,
                params,
            } => HirOp::Gate(HirGate {
                kind: *kind,
                targets: targets.iter().map(|&t| t as usize).collect(),
                controls: controls.iter().map(|&c| c as usize).collect(),
                params: params.clone(),
            }),
            IROp::Measure { qubit, cbit } => HirOp::Measure(HirMeasure {
                qubit: *qubit,
                cbit: *cbit,
            }),
        })
        .collect()
}

pub fn simulate_statevector(ir: &IR, shots: usize) -> StateVectorSimResult {
    let n = ir.num_qubits as usize;
    let size = 1usize << n;
    let statevector = StateVector::new_zero(n);
    let mut backend = Backend {
        state: statevector,
        scratch: vec![Complex::new(0.0, 0.0); size],
        classical: vec![]
    };

    let circuit_ops = ir_to_hir_ops(ir);
    execute(circuit_ops, &mut backend);

    let sv = backend.get_state();
    let mut amplitudes = Vec::with_capacity(size);

    for i in 0..size {
        let amp = sv.amplitude[i];
        let prob = amp.norm_sqr();
        amplitudes.push(AmplitudeEntry {
            state: index_to_bin(i, n),
            index: i,
            real: amp.re,
            imag: amp.im,
            probability: prob,
        });
    }

    let counts = if shots > 0 {
        let raw_counts = sample_counts(sv, shots);
        let mut map = BTreeMap::new();
        for i in 0..size {
            if raw_counts[i] > 0 {
                map.insert(index_to_bin(i, n), raw_counts[i]);
            }
        }
        Some(map)
    } else {
        None
    };

    StateVectorSimResult {
        num_qubits: n,
        amplitudes,
        counts,
        shots,
    }
}

pub fn simulate_density_matrix(ir: &IR, trace_qubit: Option<usize>) -> DensityMatrixSimResult {
    let n = ir.num_qubits as usize;
    let sv_init = StateVector::new_zero(n);
    let dm = DensityMatrix::pure_state(&sv_init);
    let dmsize = dm.data.len();

    let mut backend = Backend {
        state: dm,
        scratch: vec![Complex::new(0.0, 0.0); dmsize],
        classical: vec![]
    };

    let circuit_ops = ir_to_hir_ops(ir);
    execute(circuit_ops, &mut backend);

    let final_dm = if let Some(q) = trace_qubit {
    DensityMatrix::partial_trace(backend.get_state(), q, n)
        } else {
            (*backend.get_state()).clone()
        };

    let dim = 1usize << final_dm.n;
    let mut matrix_real = vec![vec![0.0; dim]; dim];
    let mut matrix_imag = vec![vec![0.0; dim]; dim];

    for r in 0..dim {
        for c in 0..dim {
            let val = final_dm.data[r * dim + c];
            matrix_real[r][c] = val.re;
            matrix_imag[r][c] = val.im;
        }
    }

    DensityMatrixSimResult {
        num_qubits: final_dm.n,
        dimension: dim,
        traced_qubit: trace_qubit,
        matrix_real,
        matrix_imag,
    }
}

impl StateVectorSimResult {
    pub fn to_display_string(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "=== Quantum Statevector Simulation ({} Qubits) ===\n\n",
            self.num_qubits
        ));
        out.push_str("State Amplitudes & Probabilities:\n");
        for entry in &self.amplitudes {
            if entry.probability > 1e-9 {
                let sign = if entry.imag >= 0.0 { "+" } else { "-" };
                out.push_str(&format!(
                    "|{}> : {:.6} {} {:.6}i  (Prob: {:.4}%)\n",
                    entry.state,
                    entry.real,
                    sign,
                    entry.imag.abs(),
                    entry.probability * 100.0
                ));
            }
        }

        if let Some(counts) = &self.counts {
            out.push_str(&format!(
                "\nMeasurement Sampling ({} Shots):\n",
                self.shots
            ));
            out.push_str("{\n");
            for (state, count) in counts {
                let pct = (*count as f64 / self.shots as f64) * 100.0;
                out.push_str(&format!("  \"{}\": {}  ({:.2}%)\n", state, count, pct));
            }
            out.push_str("}\n");
        }

        out
    }
}

impl DensityMatrixSimResult {
    pub fn to_display_string(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "=== Density Matrix Simulation ({} Qubits, {}x{} Matrix) ===\n",
            self.num_qubits, self.dimension, self.dimension
        ));
        if let Some(q) = self.traced_qubit {
            out.push_str(&format!("Partial trace applied to qubit q{}.\n", q));
        }
        out.push_str("\nDensity Matrix (Real + Imaginary):\n");
        for r in 0..self.dimension {
            for c in 0..self.dimension {
                let re = self.matrix_real[r][c];
                let im = self.matrix_imag[r][c];
                let sign = if im >= 0.0 { "+" } else { "-" };
                out.push_str(&format!("{:.4}{}{:.4}i  ", re, sign, im.abs()));
            }
            out.push_str("\n");
        }
        out
    }
}
