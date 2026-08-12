// use crate::state_vector::statevector::*;
// use crate::execution::execution::execute;
// use crate::backend::backend::Backend;
// use crate::ir::hir::{GateKind, HirCircuit, HirOp};
// use num_complex::Complex;
// const WIDTH:usize=4;
// const HEIGHT:usize=4;
// const NUM_QUBITS:usize=WIDTH*HEIGHT;
// fn position_to_qubits(x:usize,y:usize,width:usize)->usize{
//     return x+y*width;
// }
// pub fn shapedetection(){
//     let vertices:Vec<(f64,f64)>=vec![
//         (1.0,1.0),(3.0,1.0),(2.0,3.0)
//     ];
//     let state = StateVector::new_zero(NUM_QUBITS);
//     let vertex_qubits: Vec<usize> = vertices
//     .iter()
//     .map(|&(x, y)| position_to_qubits(x as usize, y as usize, WIDTH))
//     .collect();
//     println!("{:?}", vertex_qubits);
//     let mut circuit=vec![HirCircuit::HirRep(GateKind::H, vec![vertex_qubits[0]], vec![], vec![])];
//     for &i in &vertex_qubits[1..]{
//         circuit.push(HirCircuit::HirRep(GateKind::CX, vec![i], vec![vertex_qubits[0]], vec![]));
//     }
//     let size=1<<NUM_QUBITS;
//      let mut backend = Backend { state, scratch: vec![Complex::new(0.0,0.0); size] };
//      execute(circuit, &mut backend);
//     for (index,amplitude) in backend.get_state().amplitude.iter().enumerate(){
//     if(amplitude.re.abs())>1e-10{
//         println!("{:.6} => {:.6}",index,amplitude);}
//     }
// }