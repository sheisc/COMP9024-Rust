pub const KNAPSACK_INVALID_VALUE: i64 = -1;

/// Indices (row/col) are kept signed (i64), like `long` in the C version,
/// so that "k = col - weight" can be tested for k >= 0.
pub struct KnapsackInfo {
    pub values: Vec<i64>,
    pub weights: Vec<i64>,
    pub num_of_items: i64,
    pub capacity: i64,
    /// (num_of_items + 1) x (capacity + 1) table, stored row by row
    pub dp_table: Vec<i64>,
    // for visualizing the algorithm
    pub visited: Vec<bool>,
}

impl KnapsackInfo {
    pub fn new(values: &[i64], weights: &[i64], capacity: i64) -> Self {
        let n = values.len() as i64;
        let size = ((n + 1) * (capacity + 1)) as usize;
        KnapsackInfo {
            values: values.to_vec(),
            weights: weights.to_vec(),
            num_of_items: n,
            capacity,
            dp_table: vec![KNAPSACK_INVALID_VALUE; size],
            visited: vec![false; size],
        }
    }

    fn idx(&self, i: i64, j: i64) -> usize {
        assert!(i >= 0 && i <= self.num_of_items && j >= 0 && j <= self.capacity);
        (i * (self.capacity + 1) + j) as usize
    }

    /// DpTableElement(pKnapsack, i, j)
    pub fn dp(&self, i: i64, j: i64) -> i64 {
        self.dp_table[self.idx(i, j)]
    }

    pub fn set_dp(&mut self, i: i64, j: i64, v: i64) {
        let x = self.idx(i, j);
        self.dp_table[x] = v;
    }

    /// DpTableElementVisited(pKnapsack, i, j)
    pub fn visited(&self, i: i64, j: i64) -> bool {
        self.visited[self.idx(i, j)]
    }

    pub fn set_visited(&mut self, i: i64, j: i64, v: bool) {
        let x = self.idx(i, j);
        self.visited[x] = v;
    }

    // r is the row number in the dpTable, from 1 to n
    pub fn item_value(&self, r: i64) -> i64 {
        self.values[(r - 1) as usize]
    }

    // r is the row number in the dpTable, from 1 to n
    pub fn item_weight(&self, r: i64) -> i64 {
        self.weights[(r - 1) as usize]
    }

    pub fn print(&self, row: i64, col: i64) {
        print!("{:>9}{:>9}{:>9}", "weights", "values", "item");
        for j in 0..=self.capacity {
            print!("{:9}", j);
        }
        println!();

        for i in 0..=self.num_of_items {
            if i != 0 {
                print!("{:9}{:9}{:9}", self.item_weight(i), self.item_value(i), i);
            } else {
                print!("{:>9}{:>9}{:>9}", " ", " ", " ");
            }
            for j in 0..=self.capacity {
                print!("{:9}", self.dp(i, j));
            }
            println!();
        }
        println!();

        self.print_all_choices(row, col);
    }

    fn print_all_choices(&self, row: i64, col: i64) {
        let mut choices = Vec::new();
        self.visit_choice_dag(row, col, &mut choices);
    }
}

impl KnapsackInfo {
    /*
        'choices' collects the coins used along the current path.
     */
    fn visit_choice_dag(&self, row: i64, col: i64, choices: &mut Vec<i64>) {
        if col == 0 {
            // leaf node
            print!("Choices: ");
            for c in choices.iter() {
                print!("{} ", c);
            }
            println!();
        } else {
            // (row > 0 guard: there is no item in row 0)
            if row > 0 {
                let k = col - self.item_weight(row);
                if k >= 0 && self.dp(row, k) > 0 {
                    // the item included
                    choices.push(self.item_weight(row));
                    self.visit_choice_dag(row, k, choices);
                    choices.pop();
                }
            }
            if row - 1 >= 0 && self.dp(row - 1, col) > 0 {
                // the item excluded
                self.visit_choice_dag(row - 1, col, choices);
            }
        }
    }
}

/*
    Top-down.

    Memorize the solutions for the solved sub-problems.
 */
pub fn solve_knapsack_mem(k: &mut KnapsackInfo, n: i64, cap: i64) -> i64 {
    assert!(n >= 0 && n <= k.num_of_items && cap >= 0 && cap <= k.capacity);

    if k.dp(n, cap) != KNAPSACK_INVALID_VALUE {
        return k.dp(n, cap);
    }

    let v = if cap == 0 {
        1
    } else if n == 0 {
        0
    } else if k.item_weight(n) > cap {
        solve_knapsack_mem(k, n - 1, cap)
    } else {
        let w = cap - k.item_weight(n);
        let included = solve_knapsack_mem(k, n, w);
        let excluded = solve_knapsack_mem(k, n - 1, cap);
        included + excluded
    };
    k.set_dp(n, cap, v);
    v
}

/*
    Bottom-up.
 */
pub fn solve_knapsack_tabulation(k: &mut KnapsackInfo, n: i64, cap: i64) -> i64 {
    assert!(n >= 0 && n <= k.num_of_items && cap >= 0 && cap <= k.capacity);

    if k.dp(n, cap) != KNAPSACK_INVALID_VALUE {
        return k.dp(n, cap);
    }

    // row 0
    for col in 1..=k.capacity {
        k.set_dp(0, col, 0);
    }
    // col 0
    for row in 0..=k.num_of_items {
        k.set_dp(row, 0, 1);
    }
    // other rows
    for row in 1..=k.num_of_items {
        for col in 1..=k.capacity {
            if col < k.item_weight(row) {
                k.set_dp(row, col, k.dp(row - 1, col));
            } else {
                let w = col - k.item_weight(row);
                let included = k.dp(row, w);
                let excluded = k.dp(row - 1, col);
                k.set_dp(row, col, included + excluded);
            }
        }
    }
    k.dp(n, cap)
}
