use serde::Serialize;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash,Serialize)]
pub enum GateKind {
    H, X, Y, Z,
    CSWAP,
    CX,CZ,
    RX, RY, RZ,
    S,T,SWAP,
   I //Identity
}

#[derive(Debug)]
pub struct HirCircuit {
    pub num_qubits: u32,
    pub num_cbits: u32,
    pub ops: Vec<HirOp>,
}

#[derive(Clone, Debug)]
pub enum HirOp {
    Gate(HirGate),
    Measure(HirMeasure),
}

#[derive(Debug, Clone)]
pub struct HirGate {
    pub kind: GateKind,
    pub targets: Vec<usize>,
    pub controls: Vec<usize>,
    pub params: Vec<f64>,
}

#[derive(Debug, Clone)]
pub struct HirMeasure {
    pub qubit: u32,
    pub cbit: u32,
}

impl HirCircuit {
   pub fn hir_rep(
    gate: GateKind,
    t: Vec<usize>,
    c: Vec<usize>,
    p: Vec<f64>,
) -> HirOp {
    HirOp::Gate(HirGate {
        kind: gate,
        targets: t,
        controls: c,
        params: p,
    })
}
}

impl GateKind {
    pub fn from_token(token: &str) -> Option<Self> {
        match token.to_ascii_uppercase().as_str() {
            "H" => Some(Self::H),
            "X" => Some(Self::X),
            "Y" => Some(Self::Y),
            "Z" => Some(Self::Z),
            "RX" => Some(Self::RX),
            "RY" => Some(Self::RY),
            "RZ" => Some(Self::RZ),
            "CNOT" => Some(Self::CX),
            "CZ" => Some(Self::CZ),
            "SWAP"=> Some(Self::SWAP),
            "S"=> Some(Self::S),
            "T"=> Some(Self::T),
            "CSWAP"=> Some(Self::CSWAP),
            _ => None,
        }
    }
}
