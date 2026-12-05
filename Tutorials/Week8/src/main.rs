mod bitree;
mod queue;
mod stack;

use bitree::*;
use std::process::Command;

// Run a shell command, like system() in C
fn system(cmd: &str) {
    let _ = Command::new("sh").arg("-c").arg(cmd).status();
}

fn print_node_info(node: &BiTreeNodePtr) {
    println!("Visiting {}", node.borrow().value.name);
    node.borrow_mut().visited = true;
}

fn main() {
    // Create a binary tree
    let root = create_binary_tree();
    let root = Some(&root);

    // create a sub-directory 'images' (if it is not present) in the current directory
    system("mkdir -p images");

    // remove the *.dot and *.png files in the directory 'images'
    //system("rm -f images/*.dot images/*.png");

    //gen_one_image(root, "OurBiTree", "images/OurBiTree", 0);

    println!("*****************  PreOrderTraversal() **********************");
    pre_order_traversal(root, print_node_info);
    println!("\n");

    println!("*****************  InOrderTraversal() **********************");
    in_order_traversal(root, print_node_info);
    println!("\n");

    println!("*****************  PostOrderTraversal() **********************");
    post_order_traversal(root, print_node_info);
    println!("\n");

    println!("*****************  PreOrderTraversal2() **********************");
    reset_node_state(root);
    pre_order_traversal2(root, print_node_info);
    println!("\n");

    println!("*****************  InOrderTraversal2() **********************");
    reset_node_state(root);
    println!(
        "After completing the code in Q1-Q5 (bitree.rs), please also uncomment line {} in {}:\n",
        line!() + 3,
        file!()
    );
    //in_order_traversal2(root, print_node_info);
    println!("\n");

    println!("*****************  PostOrderTraversal2() **********************");
    reset_node_state(root);
    post_order_traversal2(root, print_node_info);
    println!("\n");

    // The heap memory of the tree is freed automatically.
}
