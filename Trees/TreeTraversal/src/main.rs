mod bi_tree;
mod queue;
mod stack;

use bi_tree::{system, BiTree, BiTreeNode, NodeState};

fn print_node_info(node: &mut BiTreeNode) {
    println!("Visiting {}", node.value.name);
    node.visited = true;
}

fn main() {
    // Create a binary tree
    let mut tree = BiTree::create_binary_tree();
    let root = tree.root;

    // create a sub-directory 'images' (if it is not present) in the current directory
    system("mkdir -p images");

    // remove the *.dot and *.png files in the directory 'images'
    //system("rm -f images/*.dot images/*.png");

    //tree.gen_one_image(root, "OurBiTree", "images/OurBiTree", 0);

    println!("*****************  PreOrderTraversal() **********************");
    tree.pre_order_traversal(root, print_node_info);
    print!("\n\n");

    println!("*****************  InOrderTraversal() **********************");
    tree.in_order_traversal(root, print_node_info);
    print!("\n\n");

    println!("*****************  PostOrderTraversal() **********************");
    tree.post_order_traversal(root, print_node_info);
    print!("\n\n");

    println!("*****************  PreOrderTraversal2() **********************");
    tree.reset_node_state(root);
    tree.pre_order_traversal2(root, print_node_info);
    print!("\n\n");

    println!("*****************  PostOrderTraversal2() **********************");
    tree.reset_node_state(root);
    tree.post_order_traversal2(root, print_node_info);
    print!("\n\n");

    println!("*****************  NonRecursiveTraversal(Preorder) **********************");
    tree.non_recursive_traversal(root, print_node_info, NodeState::FromUp);
    print!("\n\n");

    println!("*****************  NonRecursiveTraversal(Inorder) **********************");
    tree.non_recursive_traversal(root, print_node_info, NodeState::FromLeft);
    print!("\n\n");

    println!("*****************  NonRecursiveTraversal(Postorder) **********************");
    tree.non_recursive_traversal(root, print_node_info, NodeState::FromRight);
    print!("\n\n");

    // The tree is released when it goes out of scope.
}
