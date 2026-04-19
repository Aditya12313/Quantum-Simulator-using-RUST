use std::collections::HashMap;

fn main() {
//    //let a=[1,2,3];
//    let mut v:Vec<i32>=Vec::new();
//    v.push(1);
//    v.push(2);
//    v.push(3);
//    for i in &mut v{
//         *i+=50;
//    }
//    for i in &v{
//         println!("{}",i);
//    }
//    for element in &v{
//         print!("{}",element);
//    }
//    let third=&v[2];
//    //v.push(4);
//    println!("The third element is{}",third);
//    match v.get(0){
//         Some(abc)=> println!("The first element is {}",abc),
//         None=>println!("None")
//    }
//     enum Spreadsheetcell{
//         Int(i32),
//         Float(f64),
//         Text(String)
//     }
//     let row:Vec<Spreadsheetcell>=vec![
//         Spreadsheetcell::Int(3),
//         Spreadsheetcell::Text(String::from("Green")),
//         Spreadsheetcell::Float(3.14)
//     ];
//     match &row[0]{
//             Spreadsheetcell:: Int(i)=> println!("{}",i),
//             _ =>println!("Not an Integer")
//     }
    // let blue =String::from("Blue");
    // let green = String:: from("Green");

    // let mut scores:HashMap<String,i32>=HashMap::new();
    // scores.insert(blue,70);
    // scores.insert(green,110);

    // for (key,val) in scores{
    //     println!("{} {}",key,val);
    // }
        let txt:&str="Hello world wonderful wonderful world";
        let mut map:HashMap<&str,i32>=HashMap::new();

        for word in txt.split_whitespace(){
            let count:&mut i32=map.entry(word).or_insert(0);
            *count+=1;
        }
        println!("{:?}",map);
}
