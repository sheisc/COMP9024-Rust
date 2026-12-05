mod bitree;
mod queue;

use bitree::*;
use std::io::Write;
use std::process::Command;

// Run a shell command, like system() in C
fn system(cmd: &str) {
    let _ = Command::new("sh").arg("-c").arg(cmd).status();
}

fn print_node_info(node: &mut BiTreeNode) {
    print!("{} ", node.value.name);
    // For debugging
    let _ = std::io::stdout().flush();
    node.visited = true;
}

fn main() {
    let mut cnt: i64 = 0;

    // Create an empty binary tree
    let mut root: BiTreeLink = None;

    // create a sub-directory 'images' (if it is not present) in the current directory
    system("mkdir -p images");

    // remove the *.dot and *.png files in the directory 'images'
    system("rm -f images/*.dot images/*.png");

    /*
     'nums[]' contains the pre-order traversal of the following binary search tree.

                       50
                    /      \
                  20        70
                 /  \      /  \
                10  30    60  100
                      \        /
                      40      90
                             /
                            80
     */
    println!("*******************************  Testing BiTreeInsert() *******************************\n\n");
    let nums: [i64; 10] = [50, 20, 10, 30, 40, 70, 60, 100, 90, 80];
    for &num in nums.iter() {
        bi_tree_insert(&mut root, num, None);

        println!("After inserting {} ", num);

        println!("*****************  InOrderTraversal() **********************");
        in_order_traversal(&mut root, print_node_info);
        println!("\n");

        cnt += 1;
        gen_one_image(&root, "BiTreeBiTreeInsert", "images/BiTreeBiTreeInsert", cnt);
    }
    println!();

    println!("\n\n\n*******************************  Testing BiTreeSearch() *******************************\n\n");
    let target_val: i64 = 80;

    #[allow(unused_mut, unused_assignments)]
    let mut node: Option<&BiTreeNode> = None;
    println!(
        "After completing the code in Q1-Q5 (bitree.rs), please also uncomment line {} in {}:\n",
        line!() + 3,
        file!()
    );
    //node = bi_tree_search(&root, target_val);
    if let Some(n) = node {
        println!("Found: BiTreeSearch(root, {}) == {}\n", n.value.num_val, target_val);
    } else {
        println!("Not Found: BiTreeSearch(root, {}) == NULL\n", target_val);
    }

    //
    let node = bi_tree_min_value_node(&root);

    if let Some(n) = node {
        println!("BiTreeMinValueNode(root) == {}\n", n.value.num_val);
    }

    println!("\n\n\n*******************************  Testing BiTreeDelete() *******************************\n\n");
    cnt = 0;
    gen_one_image(&root, "BiTreeDelete", "images/BiTreeDelete", cnt);
    for &num in nums.iter() {
        bi_tree_delete(&mut root, num);
        println!("After deleting {} ", num);
        println!("*****************  InOrderTraversal() **********************");
        in_order_traversal(&mut root, print_node_info);
        println!("\n");
    }
    println!();

    // The heap memory of the tree is freed automatically.
}
