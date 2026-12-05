mod bi_tree;
mod queue;

use std::io::Write;

use bi_tree::{system, BiTree, BiTreeNode, Link};

fn print_node_info(node: &BiTreeNode) {
    print!("{} ", node.value.name);
    // For debugging
    let _ = std::io::stdout().flush();
}

fn test_avl_tree(nums: &[i64], cnt: &mut i64) {
    // Create an empty binary tree
    let mut tree = BiTree::new();

    print!("*******************************  Testing BiTreeInsert() *******************************\n\n\n");
    for &num in nums {
        tree.insert(Link::Root, num, None, cnt);

        println!("After inserting {} ", num);

        println!("----------------  InOrderTraversal() ----------------");
        tree.in_order_traversal(tree.root, &mut print_node_info);
        print!("\n-----------------------------------------------------\n\n");

        *cnt += 1;
        tree.gen_one_image("BiTreeBiTreeInsert", "images/BiTreeBiTreeInsert", *cnt);
    }

    print!("\n\n\n*******************************  Testing BiTreeDelete() *******************************\n\n\n");

    tree.gen_one_image("BiTreeDelete", "images/BiTreeDelete", *cnt);
    for &num in nums {
        tree.delete(Link::Root, num, cnt);
        println!("After deleting {} ", num);
        println!("----------------  InOrderTraversal() ----------------");
        tree.in_order_traversal(tree.root, &mut print_node_info);
        print!("\n-----------------------------------------------------\n\n");

        *cnt += 1;
        tree.gen_one_image("BiTreeDelete", "images/BiTreeDelete", *cnt);
    }
    println!();
    // The tree is released when it goes out of scope.
}

fn main() {
    let mut cnt: i64 = 0;

    // create a sub-directory 'images' (if it is not present) in the current directory
    system("mkdir -p images");

    // remove the *.dot and *.png files in the directory 'images'
    system("rm -f images/*.dot images/*.png");

    let nums = [50, 20, 10, 30, 40, 70, 60, 100, 90, 80];
    //let nums = [10, 20, 30, 40, 50, 60, 70, 80, 90, 100];
    test_avl_tree(&nums, &mut cnt);

    let ll_nums = [30, 20, 10];
    test_avl_tree(&ll_nums, &mut cnt);

    let rr_nums = [10, 20, 30];
    test_avl_tree(&rr_nums, &mut cnt);

    let lr_nums = [30, 10, 20];
    test_avl_tree(&lr_nums, &mut cnt);

    let rl_nums = [10, 30, 20];
    test_avl_tree(&rl_nums, &mut cnt);

    let nums201030 = [20, 10, 30];
    test_avl_tree(&nums201030, &mut cnt);

    let nums203010 = [20, 30, 10];
    test_avl_tree(&nums203010, &mut cnt);
}
