use std::collections::HashMap;

fn main() {
    // let mut v:Vec<i32>=Vec::new();
    // v.push(1);
    // v.push(2);
    // v.push(3);
    // v=reverse_vec(v);
    // for i in v{
    //     println!("{}",i);
    // }
    let txt:&str="My name is Aditya Deshmukh . Aditya Deshmukh is a good lad.";
        let mut map:HashMap<&str,i32>=HashMap::new();
    for word in txt.split_whitespace(){
            match map.get(word){
                Some(count)=>{
                    map.insert(word,count+1);
                }
                None=>{
                    map.insert(word,1);
                }
            }
    }
    println!("{:?}",map);
}




// fn reverse_vec(mut v:Vec<i32>)->Vec<i32>{
//     let len =v.len();
//         for i in 0..(len)/2{
//             let mut temp=v[i];
//             v[i]=v[len-i-1];
//             v[len-i-1]=temp;
//         }
//         return v;
// }