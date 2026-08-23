pub mod circuit;
pub mod gates;
pub mod measurement;
pub mod representation;
pub mod state_vector;
pub mod execution;
pub mod ir;
pub mod backend;
pub mod pass_manager;
pub mod density_matrix;
pub mod backends;
pub mod frontend;
//pub mod evaluation;
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
