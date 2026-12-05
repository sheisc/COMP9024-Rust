mod bitree;
mod queue;

use bitree::{create_binary_tree, gen_one_image};

// create a sub-directory 'images' (if it is not present) in the current directory,
// and remove the *.dot and *.png files in it
fn prepare_images_dir() {
    let _ = std::fs::create_dir_all("images");
    if let Ok(entries) = std::fs::read_dir("images") {
        for e in entries.flatten() {
            let p = e.path();
            if matches!(p.extension().and_then(|s| s.to_str()), Some("dot") | Some("png")) {
                let _ = std::fs::remove_file(p);
            }
        }
    }
}

fn main() {
    // Create a binary tree
    let root = create_binary_tree();

    prepare_images_dir();
    // generate one image
    gen_one_image(Some(&root), "OurBiTree", "images/OurBiTree", 0);

    // The heap memory is freed when root goes out of scope
}
