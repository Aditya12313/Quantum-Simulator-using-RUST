use num_complex::Complex;
use crate::backend::quantum_backend::QuantumBackend;
use crate::ir::hir::*;

pub trait QuantumState {
    fn apply_h(&mut self,scratch: &mut Vec<Complex<f64>>, target: usize);

    fn apply_x(&mut self,scratch: &mut Vec<Complex<f64>>, target: usize);

    fn apply_y(&mut self,scratch: &mut Vec<Complex<f64>>, target: usize);

    fn apply_z(&mut self, target: usize);

    fn apply_rx(&mut self,scratch: &mut Vec<Complex<f64>>, target: usize, theta: f64);

    fn apply_ry(&mut self,scratch: &mut Vec<Complex<f64>>, target: usize, theta: f64);

    fn apply_rz(&mut self, target: usize, theta: f64);

    fn apply_cnot(&mut self,controls: &[usize],scratch: &mut Vec<Complex<f64>>,  target: usize);

    fn apply_cz(&mut self, control: usize, scratch: &mut Vec<Complex<f64>>, target: usize);

    fn apply_cswap(&mut self, scratch: &mut Vec<Complex<f64>>, control: usize, targets: &[usize]);

    fn apply_s(&mut self,scratch: &mut Vec<Complex<f64>>, target: usize);

    fn apply_t(&mut self,scratch: &mut Vec<Complex<f64>>, target: usize);

    fn apply_swap(&mut self, scratch: &mut Vec<Complex<f64>>, targets: &[usize]);
   
}
pub struct  Backend<T:QuantumState>{
   pub state:T,
   pub scratch: Vec<Complex<f64>>,
   pub classical:Vec<usize>
}

impl <T: QuantumState> QuantumBackend for Backend<T>{
    fn execute_gate(&mut self,gate:&HirGate) {
        match gate.kind{
            GateKind::H=>{
                self.state.apply_h(&mut self.scratch,gate.targets[0]);
            }
            GateKind::X=>{
                self.state.apply_x(&mut self.scratch,gate.targets[0]);
            }
            GateKind::Y=>{
                self.state.apply_y(&mut self.scratch,gate.targets[0]);
            }
            GateKind::Z=>{
                self.state.apply_z(gate.targets[0]);
            }
             GateKind::CX=>{
                        self.state.apply_cnot( &gate.controls,&mut self.scratch, gate.targets[0]);
                    }
            GateKind::RX=>{
                        self.state.apply_rx(&mut self.scratch, gate.targets[0],gate.params[0]);
                    }
                    GateKind::RY=>{
                        self.state.apply_ry(&mut self.scratch, gate.targets[0],gate.params[0]);
                    }
                    GateKind::RZ=>{
                        self.state.apply_rz( gate.targets[0],gate.params[0]);
                    }
                    GateKind::CZ=>{
                        self.state.apply_cz( gate.controls[0],&mut self.scratch, gate.targets[0]);
                    }
                    GateKind::CSWAP=>{
                        self.state.apply_cswap(&mut self.scratch, gate.controls[0], &[gate.targets[0],gate.targets[1]]);
                    }
                     GateKind:: S=>{
                        self.state.apply_s(&mut self.scratch,gate.targets[0]);
                    }
                    GateKind::T=>{
                        self.state.apply_t(&mut self.scratch,gate.targets[0]);
                    }
                    GateKind::SWAP=>{
                        self.state.apply_swap(&mut self.scratch, &[gate.targets[0],gate.targets[1]]);
                    }
                    _=>{}
        }
             
    }

            
}
impl<T: QuantumState> Backend<T> {
    pub fn get_state(&self) -> &T {
        &self.state
    }

    pub fn get_state_mut(&mut self) -> &mut T {
        &mut self.state
    }
    pub fn set_classical_bit(
    &mut self,
    cbit: usize,
    value: usize,
) {
    self.classical[cbit] = value;
}

pub fn get_classical_bit(
    &self,
    cbit: usize,
) -> usize {
    self.classical[cbit]
}
}
