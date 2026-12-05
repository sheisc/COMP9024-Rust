mod huffman;

use huffman::HuffmanInfo;
use std::process::Command;

fn main() {
    // create a sub-directory 'images' (if it is not present) in the current directory
    let _ = std::fs::create_dir_all("images");
    // remove the *.dot and *.png files in the directory 'images'
    let _ = Command::new("sh").arg("-c").arg("rm -f images/*.dot images/*.png").status();

    let text = "Data Structures";
    println!("Original text: {}", text);

    let info = HuffmanInfo::from_text(text);
    let encoded_text = info.encode(text);
    println!("Encoded: {}", encoded_text);

    let decoded_text = info.decode(&encoded_text);
    println!("Decoded: {}", decoded_text);
}
