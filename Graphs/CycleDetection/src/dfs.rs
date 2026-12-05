//! Depth First Search (recursive)
//!
//! Not used by main() (kept from the original C project, where RecursiveDFS() is also unused here).

#![allow(dead_code)]

use crate::graph::{Graph, CONNECTED};

impl Graph {
    fn gen_dfs_image(&self, cnt: usize, visited: &[bool]) {
        if self.is_directed {
            self.gen_one_image("DfsDirected", "images/DfsDirected", cnt, Some(visited));
        } else {
            self.gen_one_image("DfsUndirected", "images/DfsUndirected", cnt, Some(visited));
        }
    }

    fn depth_first_search(&mut self, u: usize, visited: &mut [bool], img_cnt: &mut usize) {
        visited[u] = true;
        // u is on the call stack now (drawn as a box in the images)
        self.nodes[u].onstack = true;
        println!("visiting {}", self.nodes[u].name);

        *img_cnt += 1;
        self.gen_dfs_image(*img_cnt, visited);

        // recursively visit the adjacent nodes of u, if they have not been visited yet
        for v in 0..self.n {
            if self.matrix_element(u, v) == CONNECTED && !visited[v] {
                self.depth_first_search(v, visited, img_cnt);
            }
        }
        self.nodes[u].onstack = false;
    }

    pub fn recursive_dfs(&mut self) {
        let mut visited = vec![false; self.n];
        for node in self.nodes.iter_mut() {
            node.onstack = false;
        }
        let mut img_cnt = 0;
        self.gen_dfs_image(img_cnt, &visited);

        for u in 0..self.n {
            if !visited[u] {
                self.depth_first_search(u, &mut visited, &mut img_cnt);
            }
        }
        println!();
    }
}
