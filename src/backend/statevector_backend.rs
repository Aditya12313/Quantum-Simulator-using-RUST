use crate::state_vector::statevector::StateVector;
use crate::gates::CNOT::CNOT::cnotgate;
use crate::gates::CSWAP::CSWAP::cswap_gate;
use crate::gates::CZ::cz::czgate;
use crate::gates::H::H::hgate;
use crate::gates::Rx::rx::Rxgate;
use crate::gates::Ry::ry::rygate;
use crate::gates::Rz::rz::Rzgate;
use crate::gates::X::X::xgate;
use crate::gates::Y::Y::ygate;
use crate::gates::Z::Z::zgate;
use crate::backend::quantum_backend::quantum_backend;
use crate::IR::hir::*;

pub struct StatevectorBackend{
   pub sv:StateVector
}

impl quantum_backend for StatevectorBackend{
    fn execute_gate(&mut self,gate:&HirGate) {
        match gate.kind{
            GateKind::H=>{
                hgate(&mut self.sv,gate.targets[0]);
            }
            GateKind::X=>{
                xgate(&mut self.sv,gate.targets[0]);
            }
            GateKind::Y=>{
                ygate(&mut self.sv,gate.targets[0]);
            }
            GateKind::Z=>{
                zgate(&mut self.sv,gate.targets[0]);
            }
             GateKind::CX=>{
                        cnotgate(&mut self.sv, &gate.controls, gate.targets[0]);
                    }
            GateKind::RX=>{
                        Rxgate(&mut self.sv, gate.targets[0],gate.params[0]);
                    }
                    GateKind::RY=>{
                        rygate(&mut self.sv, gate.targets[0],gate.params[0]);
                    }
                    GateKind::RZ=>{
                        Rzgate(&mut self.sv, gate.targets[0],gate.params[0]);
                    }
                    GateKind::CZ=>{
                        czgate(&mut self.sv, gate.controls[0], gate.targets[0]);
                    }
                    GateKind::CSWAP=>{
                        cswap_gate(&mut self.sv, gate.controls[0], &[gate.targets[0],gate.targets[1]]);
                    }
                    _=>{}
        }
             
    }

            
}
impl StatevectorBackend {

    pub fn get_statevector(
        &self,
    ) -> &StateVector {

        &self.sv
    }
}