use crate::state_vector::statevector::StateVector;

use crate::backend::quantum_backend::QuantumBackend;
use crate::ir::hir::*;

pub trait QuantumState {
    fn apply_h(&mut self, target: usize);

    fn apply_x(&mut self, target: usize);

    fn apply_y(&mut self, target: usize);

    fn apply_z(&mut self, target: usize);

    fn apply_rx(&mut self, target: usize, theta: f64);

    fn apply_ry(&mut self, target: usize, theta: f64);

    fn apply_rz(&mut self, target: usize, theta: f64);

    fn apply_cnot(&mut self, controls: &[usize], target: usize);

    fn apply_cz(&mut self, control: usize, target: usize);

    fn apply_cswap(&mut self, control: usize, targets: &[usize]);

   
}
pub struct  Backend<T:QuantumState>{
   pub state:T,
}

impl <T: QuantumState> QuantumBackend for Backend<T>{
    fn execute_gate(&mut self,gate:&HirGate) {
        match gate.kind{
            GateKind::H=>{
                self.state.apply_h(gate.targets[0]);
            }
            GateKind::X=>{
                self.state.apply_x(gate.targets[0]);
            }
            GateKind::Y=>{
                self.state.apply_y(gate.targets[0]);
            }
            GateKind::Z=>{
                self.state.apply_z(gate.targets[0]);
            }
             GateKind::CX=>{
                        self.state.apply_cnot( &gate.controls, gate.targets[0]);
                    }
            GateKind::RX=>{
                        self.state.apply_rx( gate.targets[0],gate.params[0]);
                    }
                    GateKind::RY=>{
                        self.state.apply_ry( gate.targets[0],gate.params[0]);
                    }
                    GateKind::RZ=>{
                        self.state.apply_rz( gate.targets[0],gate.params[0]);
                    }
                    GateKind::CZ=>{
                        self.state.apply_cz( gate.controls[0], gate.targets[0]);
                    }
                    GateKind::CSWAP=>{
                        self.state.apply_cswap( gate.controls[0], &[gate.targets[0],gate.targets[1]]);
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
}
