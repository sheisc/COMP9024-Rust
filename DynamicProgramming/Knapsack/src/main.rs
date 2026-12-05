mod knapsack;
mod knapsack2dot;

use knapsack::KnapsackInfo;
use knapsack2dot::knapsack_gen_one_image;

type KnapsackSolveFn = fn(&mut KnapsackInfo, i64, i64) -> i64;

#[allow(clippy::too_many_arguments)]
fn test_knapsack_solver(
    img_count: &mut i64,
    values: &[i64],
    weights: &[i64],
    capacity: i64,
    knapsack_solve: KnapsackSolveFn,
    row: i64,
    col: i64,
) {
    let mut k = KnapsackInfo::new(values, weights, capacity);
    // query
    let res = knapsack_solve(&mut k, row, col);
    print!("\nKnapsack() = {} \n\n", res);
    k.print(row, col);

    knapsack_gen_one_image("Knapsack", "images/Knapsack", *img_count, &mut k, row, col);
    *img_count += 1;
}

/// Create the sub-directory 'images' (if not present) and remove the *.dot and *.png files in it.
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
    // create a sub-directory 'images' (if it is not present) in the current directory
    // remove the *.dot and *.png files in the directory 'images'
    prepare_images_dir();
    let mut img_count = 0;

    let values = [300, 200, 200, 500];
    let weights = [2, 1, 5, 3];

    // Subset sum
    // let values = [5, 7, 8, 9];
    // let weights = [5, 7, 8, 9];

    let n = values.len() as i64;
    let capacity = 10;
    // 0 <= row <= n, 0 <= col <= capacity
    let row = n;
    let col = capacity;

    // Bottom up
    test_knapsack_solver(&mut img_count, &values, &weights, capacity, knapsack::solve_knapsack_tabulation, row, col);
    // Top down
    test_knapsack_solver(&mut img_count, &values, &weights, capacity, knapsack::solve_knapsack_mem, row, col);
}
