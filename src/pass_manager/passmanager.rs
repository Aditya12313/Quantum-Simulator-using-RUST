use crate::ir::hir::*;

/// True for the single-qubit, self-inverse gates this pass knows how to cancel.
#[inline]
fn is_cancellable(kind: GateKind) -> bool {
    matches!(kind, GateKind::H | GateKind::X | GateKind::Z)
}

pub fn passmanager(circuit: Vec<HirOp>, q: usize) -> Vec<HirOp> {
    let mut rows: Vec<Vec<GateKind>> = vec![Vec::with_capacity(circuit.len()); q];

    //--------------------------------------------------------
    // Build a per-qubit timeline of gates
    //--------------------------------------------------------
    for op in &circuit {
        match op {
            HirOp::Gate(g) => {
                if g.controls.is_empty() && is_cancellable(g.kind) {
                    rows[g.targets[0]].push(g.kind);
                } else {
                    for &t in &g.targets {
                        rows[t].push(GateKind::I);
                    }
                    for &c in &g.controls {
                        rows[c].push(GateKind::I);
                    }
                }
            }
            HirOp::Measure(_) => {}
        }
    }

    //--------------------------------------------------------
    // Cancel adjacent runs of the same self-inverse gate on each qubit
    //--------------------------------------------------------
    for row in &mut rows {
        let mut j = 0;

        while j < row.len() {
            if row[j] == GateKind::I || !is_cancellable(row[j]) {
                j += 1;
                continue;
            }

            let gate = row[j];
            let start = j;
            let mut count = 0;
            let mut k = j;

            while k < row.len() {
                match row[k] {
                    GateKind::I => k += 1,
                    g if g == gate => {
                        count += 1;
                        k += 1;
                    }
                    _ => break,
                }
            }

            // Odd count -> one gate survives; even count -> all cancel.
            let keep_first = count % 2 == 1;
            let mut kept = false;

            for idx in start..k {
                if row[idx] == gate {
                    if keep_first && !kept {
                        kept = true;
                    } else {
                        row[idx] = GateKind::I;
                    }
                }
            }

            j = k;
        }
    }

    //--------------------------------------------------------
    // Reconstruct the optimized circuit
    //--------------------------------------------------------
    let mut fin_circ: Vec<HirOp> = Vec::with_capacity(circuit.len());
    let mut ptr = vec![0usize; q];

    for op in &circuit {
        match op {
            HirOp::Gate(g) => {
                if g.controls.is_empty() && is_cancellable(g.kind) {
                    let qubit = g.targets[0];

                    if rows[qubit][ptr[qubit]] != GateKind::I {
                        fin_circ.push(HirCircuit::hir_rep(
                            g.kind,
                            g.targets.clone(),
                            vec![],
                            vec![],
                        ));
                    }

                    ptr[qubit] += 1;
                } else {
                    fin_circ.push(HirOp::Gate(g.clone()));

                    for &t in &g.targets {
                        ptr[t] += 1;
                    }
                    for &c in &g.controls {
                        ptr[c] += 1;
                    }
                }
            }

            // Fixed: measurements were previously dropped here.
            HirOp::Measure(m) => {
                fin_circ.push(HirOp::Measure(m.clone()));
            }
        }
    }

    fin_circ
}