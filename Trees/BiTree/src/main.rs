mod expr;

fn main() {
    // Create a binary tree
    let expr = expr::expression();

    // Perform a postorder traversal of the binary tree
    let result = expr::eval_expression(&expr);

    // Output the result
    println!("\n9000 + (6 * 4) == {}", result);

    // The heap memory is freed when expr goes out of scope
}
