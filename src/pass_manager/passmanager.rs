use crate::ir::hir::*;
pub fn passmanager(circuit: Vec<HirOp>, q: usize) -> Vec<HirOp> {
    let mut rows: Vec<Vec<GateKind>> =vec![Vec::new(); q];

    for op in &circuit {
        match op {
            HirOp::Gate(g) => {
                if g.controls.is_empty()
                    && (g.kind == GateKind::H
                        || g.kind == GateKind::X
                        || g.kind == GateKind::Z)
                {
                    rows[g.targets[0]].push(g.kind);
                }
                else {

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
    // Optimize each row
    //--------------------------------------------------------

    for row in &mut rows {

        let mut j = 0;

        while j < row.len() {

            // ignore identities
            if row[j] == GateKind::I {
                j += 1;
                continue;
            }

            let gate = row[j];

            // optimize only H/X/Z
            if gate != GateKind::H
                && gate != GateKind::X
                && gate != GateKind::Z
            {
                j += 1;
                continue;
            }

            let start = j;
            let mut count = 0;
            let mut k = j;

            while k < row.len() {

                // identities don't break runs
                if row[k] == GateKind::I {
                    k += 1;
                    continue;
                }

                if row[k] == gate {
                    count += 1;
                    k += 1;
                    continue;
                }

                // new gate encountered
                break;
            }

            //----------------------------------
            // even count -> remove all
            //----------------------------------

            if count % 2 == 0 {

                for idx in start..k {
                    if row[idx] == gate {
                        row[idx] = GateKind::I;
                    }
                }
            }

            //----------------------------------
            // odd count -> keep first only
            //----------------------------------

            else {

                let mut first = true;

                for idx in start..k {

                    if row[idx] == gate {

                        if first {
                            first = false;
                        }
                        else {
                            row[idx] = GateKind::I;
                        }
                    }
                }
            }

            j = k;
        }
    }

    //--------------------------------------------------------
    // Reconstruct optimized circuit
    //--------------------------------------------------------

    let mut fin_circ: Vec<HirOp> = Vec::new();

    // pointers into each qubit row
    let mut ptr = vec![0usize; q];

    for op in &circuit {

        match op {

            HirOp::Gate(g) => {

                if g.controls.is_empty()
                    && (g.kind == GateKind::H
                        || g.kind == GateKind::X
                        || g.kind == GateKind::Z)
                {
                    let qubit = g.targets[0];

                    if rows[qubit][ptr[qubit]]
                        != GateKind::I
                    {
                        fin_circ.push(
                            HirCircuit::HirRep(
                                g.kind,
                                g.targets.clone(),
                                vec![],
                                vec![],
                            )
                        );
                    }

                    ptr[qubit] += 1;
                }

                else {

                    fin_circ.push(
                        HirOp::Gate(g.clone())
                    );

                    for &t in &g.targets {
                        ptr[t] += 1;
                    }

                    for &c in &g.controls {
                        ptr[c] += 1;
                    }
                }
            }

            HirOp::Measure(_m) => {
               
            
            }
        }
    }

    fin_circ
}