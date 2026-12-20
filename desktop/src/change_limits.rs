pub fn fits(files: usize, bytes: usize) -> bool {
    files >= 1 && files <= 8 && bytes <= 64000
}
