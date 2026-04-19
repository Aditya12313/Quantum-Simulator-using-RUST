use std::io;
use axum::{
    routing::post,
    Json,Router,
};
use serde::{Deserialize,Serialize};
use std::net::SocketAddr;
#[derive(Deserialize)]
struct CalcRequest{
    expression:String,
}

#[derive(Serialize)]
struct  CalcResponse{
    result:i32,
}

fn calculate(s: String)->i32{
    let mut ans:i64=0;
    let mut sign:i64 =1;
    let mut currNum:i64=0;
    let mut st:Vec<i64>=Vec::new();
    let mut chars:Vec<char>=s.chars().collect();
    let mut i=0;
    while i<chars.len(){
        let c=chars[i];

        if c.is_ascii_digit() {
            while i<chars.len() && chars[i].is_ascii_digit(){
                currNum=currNum*10+(chars[i] as i64 -'0' as i64);
                i+=1;
            }
            ans+=currNum*sign;
            currNum=0;
            continue;
        }
        else if c=='+'{
            sign=1;
        }
        else if c=='-'{
            sign=-1;
        }
        else if c=='('{
            st.push(ans);
            st.push(sign);
            ans=0;
            sign=1;
        }
        else if c==')'{
            let prev_sign=st.pop().unwrap();
            let prev_res=st.pop().unwrap();

            ans=prev_res+ans*prev_sign;
        }
        i+=1;
    }

 return ans as i32;
}
    #[tokio::main]
async fn main() {
    let app=Router::new().route("/calculate", post(calculate_handler));
    let addr=SocketAddr::from(([127,0,0,1],3000));
    println!("Server running on http://{}",addr);
    axum::serve(tokio::net::TcpListener::bind(addr).await.unwrap(),app).await.unwrap();
}

async  fn calculate_handler(Json(payload):Json<CalcRequest>)->Json<CalcResponse>{
    let result=calculate(payload.expression);
    Json(CalcResponse { result })
}
