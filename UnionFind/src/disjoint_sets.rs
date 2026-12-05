use std::fmt::Write as _;
use std::fs;
use std::process::Command;

pub type DjsetInt = i64;

/*
    disjoint_sets_union(djs, 0, 2);

    disjoint_sets_union(djs, 4, 2);

    disjoint_sets_union(djs, 3, 1);

       2              1
      /  \           /
     0    4         3
 */
pub struct DisjointSets {
    /*
        If parents[i] == i,
            node i is the representative of a disjoint set.

        node parents[i] is the parent of node i
     */
    parents: Vec<DjsetInt>,
    /*
        When parents[i] == i,
            ranks[i] is approximately the height of the tree (representing a disjoint set).
        Due to path compression in find(), the height is not precise enough.
        That is why it is named as rank, rather than height.
     */
    ranks: Vec<DjsetInt>,
    // total number of nodes
    n: DjsetInt,
    // counter for generated images
    img_count: i64,
}

impl DisjointSets {
    /*
        Create disjoint sets which contain n node ids.
        At the beginning, there are n disjoint sets, where parents[i] is initialized with i.
        The rank of each disjoint set is set to be 1.
     */
    pub fn new(n: DjsetInt) -> Self {
        DisjointSets {
            parents: (0..n).collect(),
            ranks: vec![1; n as usize],
            n,
            img_count: 0,
        }
    }

    /*
        Return the representative of the set containing node i.
     */
    pub fn find(&mut self, i: DjsetInt) -> DjsetInt {
        let p = self.parents[i as usize];
        if p == i {
            i
        } else {
            let rep = self.find(p);
            // path compression
            self.parents[i as usize] = rep;
            rep
        }
    }

    /*
        If x and y are in two disjoint sets,
            merge the two disjoint sets into one.
     */
    pub fn union(&mut self, x: DjsetInt, y: DjsetInt) {
        let x_rep = self.find(x) as usize;
        let y_rep = self.find(y) as usize;

        if x_rep == y_rep {
            return;
        }

        if self.ranks[x_rep] < self.ranks[y_rep] {
            self.parents[x_rep] = y_rep as DjsetInt;
        } else if self.ranks[x_rep] > self.ranks[y_rep] {
            self.parents[y_rep] = x_rep as DjsetInt;
        } else {
            self.parents[x_rep] = y_rep as DjsetInt;
            self.ranks[y_rep] += 1;
        }
    }

    pub fn display(&mut self) {
        self.gen_one_image("DisjointSets", "images/DisjointSets", self.img_count);
        self.img_count += 1;
    }

    ////////////////////////////// DisjointSets2Dot (for visualizing the algorithm) ///////////////////////////////////////
    /*
        Dot Files

        As in the C version, the address of parents[i] is used as the node id in the dot file.
     */
    pub fn to_dot(&self, file_path: &str, graph_name: &str) {
        let mut dot = String::new();
        let _ = writeln!(dot, "digraph {} {{", graph_name);
        for i in 0..self.n as usize {
            let p = self.parents[i] as usize;
            if p != i {
                // one edge
                let _ = writeln!(dot, "\"{:p}\" -> \"{:p}\" ", &self.parents[i], &self.parents[p]);
            }
            // one node
            let _ = writeln!(dot, "\"{:p}\" [label=\"i={}_r={}\"] [shape=box]", &self.parents[i], i, self.ranks[i]);
        }
        dot.push_str("}\n");
        let _ = fs::write(file_path, dot);
    }

    pub fn gen_one_image(&self, graph_name: &str, file_name: &str, seq_no: i64) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

        self.to_dot(&dot_file_name, graph_name);

        let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
        // Execute the command in a child process (fork() + exec() on Linux), like system() in C
        let _ = Command::new("sh").arg("-c").arg(&command).status();
    }
}
