// fn main() {
// let v=vec!(1,2,3);

// println!("{}",largestElement(v));

// let s=vec!('a','b','c');
// // for element in s{
// //     println!("{}",element);
// // }

// println!("{}",largestElement(s))
// }

// fn largestElement<T: PartialOrd+Copy>(v:Vec<T>)->T{
//     let mut largest:T=v[0];
//     for element in v{
//         if largest<element{
//             largest=element;
//         }
//     }
//     largest
// }

struct Points<T,U>{
    x: T,
    y:U
}

fn main(){
        let p1=Points{x:5,y:10};
        let p2=Points{x:44,y:11.55};
}