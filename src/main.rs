use std::io;
use quantum_sim::circuit::circuit::circuit_builder;
use quantum_sim::algorithms::imagedetection::shapedetection;

fn main(){
        let mut input=String::new();
        println!("Enter the choice:(1,2)");
        println!("1) To build an arbitrary circuit");
        println!("2) To give a file input to the simulator for a specific implementation");
        io::stdin().read_line(&mut input).unwrap();
        let option:usize=input.trim().parse().unwrap(); 
        if option==1{circuit_builder();}
        if option==2{shapedetection();}
    }

