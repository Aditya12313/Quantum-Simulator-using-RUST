fn main() {
    const A: u32=100;
    print!("The constant value of A is: {}", A);

    let x=5;
    println!("The first value of x is {}",x);
    let x="SEVENTY";
    println!("The second value of x is {}",x);

    let tup=("Poems: ",7);
    let (hobby,poem_count)=tup;
    println!("{}, {}",tup.0,tup.1);
    
    let mut newArray=[10,20,30,40,50];
    let mut i=0;
    while i<3 {
        println!("{}",newArray[i]);
        i=i+1;
       
    }
    for  element in newArray{
         
            println!("{}",element);
    }
    // let res=sum(32, 45);
    // println!("The sum is {}", res);
    println!("The recurssion starts now!!");
    printn(0);
}
fn printn(mut x: i32) {
     if x>5 {return;}
     println!("{}",x);
     printn(x+1);    
}  
