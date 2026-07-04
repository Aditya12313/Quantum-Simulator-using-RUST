use crate::ir::hir::*;
pub trait quantum_backend{
    fn execute_gate(&mut self,gate:&HirGate);
}