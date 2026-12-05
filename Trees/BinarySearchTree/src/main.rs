mod bitree;
mod queue;

use std::io::Write;

use bitree::{bi_tree_delete, bi_tree_insert, bi_tree_min_value_node, gen_one_image, in_order_traversal, BiTreeNode, Link};

fn print_node_info(node: &mut BiTreeNode) {
    print!("{} ", node.value.name);
    // For debugging
    let _ = std::io::stdout().flush();
    node.visited = true;
}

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
    let mut cnt: i64 = 0;

    // Create an empty binary tree
    let mut root: Link = None;

    prepare_images_dir();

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
    for &n in nums.iter() {
        bi_tree_insert(&mut root, n, None);

        //root = bitree::bi_tree_insert2(root, n, None);

        println!("After inserting {} ", n);

        println!("*****************  InOrderTraversal() **********************");
        in_order_traversal(root.as_deref_mut(), &mut print_node_info);
        println!("\n");

        cnt += 1;
        gen_one_image(root.as_deref(), "BiTreeBiTreeInsert", "images/BiTreeBiTreeInsert", cnt);
    }
    println!();

    /*
    println!("\n\n\n*******************************  Testing BiTreeSearch() *******************************\n\n");
    let target_val: i64 = 80;

    println!("After completing the code in Q1-Q5 (bitree.rs), please also uncomment line {} in {}:\n", line!() + 1, file!());
    //let node = bitree::bi_tree_search(root.as_deref(), target_val);
    if let Some(node) = node {
        println!("Found: BiTreeSearch(root, {}) == {}\n", node.value.num_val, target_val);
    } else {
        println!("Not Found: BiTreeSearch(root, {}) == NULL\n", target_val);
    }
    */

    if let Some(node) = bi_tree_min_value_node(root.as_deref()) {
        println!("BiTreeMinValueNode(root) == {}\n", node.value.num_val);
    }

    println!("\n\n\n*******************************  Testing BiTreeDelete() *******************************\n\n");
    cnt = 0;
    gen_one_image(root.as_deref(), "BiTreeDelete", "images/BiTreeDelete", cnt);
    for &n in nums.iter() {
        bi_tree_delete(&mut root, &mut Vec::new(), n);

        //root = bitree::bi_tree_delete2(root, n);

        println!("After deleting {} ", n);
        println!("*****************  InOrderTraversal() **********************");
        in_order_traversal(root.as_deref_mut(), &mut print_node_info);
        println!("\n");
    }
    println!();

    // The heap memory is freed when root goes out of scope
}
