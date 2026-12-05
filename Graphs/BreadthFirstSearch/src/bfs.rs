//! Breadth First Search

use crate::graph::{Graph, CONNECTED};
use crate::queue::Queue;

impl Graph {
    fn gen_bfs_image(&self, cnt: usize, visited: &[bool]) {
        if self.is_directed {
            self.gen_one_image("BfsDirected", "images/BfsDirected", cnt, Some(visited));
        } else {
            self.gen_one_image("BfsUndirected", "images/BfsUndirected", cnt, Some(visited));
        }
    }

    /// Visit all nodes reachable from u, level by level, using a FIFO queue.
    /// A node may be enqueued more than once; it is marked visited when dequeued.
    fn breadth_first_search(&self, u: usize, visited: &mut [bool], img_cnt: &mut usize) {
        assert!(self.is_legal_node_num(u));
        let mut queue = Queue::new();
        queue.enqueue(u);
        while !queue.is_empty() {
            print!("\t\t\t");
            queue.print();
            let cur = queue.dequeue();
            if !visited[cur] {
                visited[cur] = true;
                println!("visiting {} ", self.nodes[cur].name);

                *img_cnt += 1;
                self.gen_bfs_image(*img_cnt, visited);

                for v in 0..self.n {
                    if self.matrix_element(cur, v) == CONNECTED && !visited[v] {
                        queue.enqueue(v);
                    }
                }
            }
        }
        println!();
    }

    pub fn bfs(&self) {
        let mut visited = vec![false; self.n];
        let mut img_cnt = 0;
        self.gen_bfs_image(img_cnt, &visited);
        for u in 0..self.n {
            if !visited[u] {
                println!("BreadthFirstSearch({})", u);
                self.breadth_first_search(u, &mut visited, &mut img_cnt);
            }
        }
        println!();
    }
}
