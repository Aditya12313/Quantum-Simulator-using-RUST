use crate::ir::hir::*;

/// Floating-point tolerance used for rotation cancellation.
const ANGLE_EPS: f64 = 1e-12;

/// Single-qubit self-inverse gates supported by the optimizer.
#[inline]
fn is_self_inverse(kind: GateKind) -> bool {
    matches!(kind, GateKind::H | GateKind::X | GateKind::Z)
}

/// Parameterized single-qubit rotation gates.
#[inline]
fn is_rotation(kind: GateKind) -> bool {
    matches!(kind, GateKind::RX | GateKind::RY | GateKind::RZ)
}

/// Normalize an angle to approximately [-PI, PI).
#[inline]
fn normalize_angle(angle: f64) -> f64 {
    let mut a = angle % std::f64::consts::TAU;

    if a >= std::f64::consts::PI {
        a -= std::f64::consts::TAU;
    }

    if a < -std::f64::consts::PI {
        a += std::f64::consts::TAU;
    }

    if a.abs() < ANGLE_EPS {
        0.0
    } else {
        a
    }
}

/// Returns true if two gates operate on exactly the same qubit(s).
#[inline]
fn same_qubits(a: &HirGate, b: &HirGate) -> bool {
    a.targets == b.targets && a.controls == b.controls
}

/// Optimize a quantum circuit.
///
/// Supported optimizations:
///
/// 1. H H -> I
/// 2. X X -> I
/// 3. Z Z -> I
/// 4. RX(a) RX(b) -> RX(a+b)
/// 5. RY(a) RY(b) -> RY(a+b)
/// 6. RZ(a) RZ(b) -> RZ(a+b)
/// 7. RX(a) RX(-a) -> I
/// 8. RY(a) RY(-a) -> I
/// 9. RZ(a) RZ(-a) -> I
///
pub fn passmanager(circuit: Vec<HirOp>, _q: usize) -> Vec<HirOp> {
    let mut optimized: Vec<HirOp> = Vec::with_capacity(circuit.len());

    for op in circuit {
        match op {
            HirOp::Measure(m) => {
                // Measurement is a hard barrier.
                optimized.push(HirOp::Measure(m));
            }

            HirOp::Gate(gate) => {
                // --------------------------------------------------
                // Try to optimize against the immediately preceding
                // gate.
                // --------------------------------------------------
                if let Some(HirOp::Gate(previous)) = optimized.last_mut() {
                    // --------------------------------------------------
                    // Self-inverse cancellation:
                    //
                    // H H -> I
                    // X X -> I
                    // Z Z -> I
                    // --------------------------------------------------
                    if gate.controls.is_empty()
                        && previous.controls.is_empty()
                        && is_self_inverse(gate.kind)
                        && gate.kind == previous.kind
                        && same_qubits(previous, &gate)
                    {
                        optimized.pop();
                        continue;
                    }

                    // --------------------------------------------------
                    // Rotation fusion:
                    //
                    // RX(a) RX(b) -> RX(a+b)
                    // RY(a) RY(b) -> RY(a+b)
                    // RZ(a) RZ(b) -> RZ(a+b)
                    // --------------------------------------------------
                    if gate.controls.is_empty()
                        && previous.controls.is_empty()
                        && is_rotation(gate.kind)
                        && gate.kind == previous.kind
                        && same_qubits(previous, &gate)
                    {
                        if let (Some(prev_angle), Some(curr_angle)) =
                            (previous.params.first(), gate.params.first())
                        {
                            let combined = normalize_angle(*prev_angle + *curr_angle);

                            if combined.abs() < ANGLE_EPS {
                                // RX(a) RX(-a) -> I
                                // RY(a) RY(-a) -> I
                                // RZ(a) RZ(-a) -> I
                                optimized.pop();
                            } else {
                                // Replace the previous rotation with
                                // the fused rotation.
                                previous.params[0] = combined;
                            }

                            continue;
                        }
                    }
                }

                // --------------------------------------------------
                // No optimization possible.
                // Keep the original gate.
                // --------------------------------------------------
                optimized.push(HirOp::Gate(gate));
            }
        }
    }

    optimized
}
