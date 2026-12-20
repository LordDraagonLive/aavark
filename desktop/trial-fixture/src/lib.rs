pub const LIMIT: usize = 64;

pub fn within_limit(bytes: usize) -> bool {
    bytes < LIMIT
}
