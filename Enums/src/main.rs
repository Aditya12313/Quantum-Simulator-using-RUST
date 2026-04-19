enum IpAddKnd{
    V4(u8,u8,u8,u8),
    V6(String)
}
struct IPAddr{
    Kind: IpAddKnd,
    Address: String,
}
fn main() {
    let four=IpAddKnd::V4;
    let six=IpAddKnd::V6;

    let localhost= IpAddKnd::V4(127,0,0,1);
}

fn route(ip_kind:IpAddKnd){}