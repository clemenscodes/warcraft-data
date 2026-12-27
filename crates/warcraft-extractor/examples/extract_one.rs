use casclib::open;
use std::{env, fs};
fn main() {
    let root = env::args().nth(1).expect("casc root");
    let name = env::args().nth(2).expect("casc file name");
    let out = env::args().nth(3).expect("out path");
    let storage = open(&root).expect("open CASC");
    let file = storage.entry(&name).open().expect("open entry");
    let bytes = file.read_all().expect("read");
    fs::write(&out, &bytes).expect("write");
    eprintln!("wrote {} bytes to {}", bytes.len(), out);
}
