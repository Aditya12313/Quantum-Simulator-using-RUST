// struct User{
//     UserName:String,
//     email:String,
//     sign_in_count: u64,
//     is_active: bool

// }
// fn main() {
//     let mut user1=User{
//         UserName:String::from("Aditya12321"),
//         email:String::from("Aditya@gmail.com"),
//         sign_in_count:1,
//         is_active:true
//     };
//     let name=user1.UserName;
//     user1.UserName=String::from("Aditya");

//     println!("{}",name);

// }
struct Rectangle{
    width:i32,
    height:i32,
}
impl Rectangle{
    fn area(&self)->i32{
       return self.width*self.height;
    }
}
fn main(){
    let rect1=(15464,435);
    let rect2=Rectangle{
        width:345,
        height:40
    };
    let rect_area=area(rect2);
    println!("The area of the rectangle is {}",rect_area);
}
