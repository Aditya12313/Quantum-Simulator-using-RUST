use crate::state_vector::statevector::StateVector;
use crate::gates::cnot::cnot::cnotgate;
use crate::gates::cswap::cswap::cswap_gate;
use crate::gates::cz::cz::czgate;
use crate::gates::h::h::hgate;
use crate::gates::rx::rx::rxgate;
use crate::gates::ry::ry::rygate;
use crate::gates::rz::rz::rzgate;
use crate::gates::x::x::xgate;
use crate::gates::y::y::ygate;
use crate::gates::z::z::zgate;
use crate::backend::quantum_backend::QuantumBackend;
use crate::ir::hir::*;

pub struct StatevectorBackend{
   pub sv:StateVector
}

impl QuantumBackend for StatevectorBackend{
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
                        rxgate(&mut self.sv, gate.targets[0],gate.params[0]);
                    }
                    GateKind::RY=>{
                        rygate(&mut self.sv, gate.targets[0],gate.params[0]);
                    }
                    GateKind::RZ=>{
                        rzgate(&mut self.sv, gate.targets[0],gate.params[0]);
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