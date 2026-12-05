//! Cycle detection based on depth-first search.
//!
//! As it is hard to access the nodes on the call stack, we keep a data stack
//! recording the nodes on the current DFS path. When we meet an edge u -> v
//! where v is already on the stack, the nodes from the top of the stack down
//! to v form a cycle.

use crate::graph::Graph;
use crate::stack::Stack;

// Set to true to stop detection at the first cycle found.
const STOP_DETECTION_AT_FIRST_CYCLE: bool = false;

/// Mutable state of one cycle-detection run
struct DetectState {
    visited: Vec<bool>,
    nodes_on_stack: Stack,
    cycles: usize,
    img_cnt: usize,
}

impl Graph {
    fn gen_cycle_image(&self, cnt: usize, visited: &[bool]) {
        if self.is_directed {
            self.gen_one_image("HasCycleDirected", "images/HasCycleDirected", cnt, Some(visited));
        } else {
            self.gen_one_image("HasCycleUndirected", "images/HasCycleUndirected", cnt, Some(visited));
        }
    }

    /*
        if v is already on stack
            return the number of nodes in a cycle
        else
            return 0
     */
    fn get_num_of_nodes_in_cycle(&self, v: usize, nodes_on_stack: &Stack) -> usize {
        // number of nodes in a cycle
        let mut n = 0;
        // whether v is on stack
        let mut is_on_stack = false;
        // visit each element
        let mut it = nodes_on_stack.iter();
        while it.has_next() {
            let node_id = it.next_item();
            n += 1;
            if node_id == v {
                is_on_stack = true;
                break;
            }
        }
        if !is_on_stack {
            n = 0;
        }
        println!("\n----- Test whether node {} is on stack: NumOfNodesInCycle = {} -----", v, n);
        nodes_on_stack.print();
        println!("------------------------------------------------------------------\n");
        n
    }

    fn print_nodes_in_cycle(&self, v: usize, st: &mut DetectState) {
        st.cycles += 1;
        if self.is_directed {
            print!("\n\t\t****************** Cycle {} detected (directed) *****************\n\t\t", st.cycles);
        } else {
            print!("\n\t\t****************** Cycle {} detected (undirected) *****************\n\t\t", st.cycles);
        }
        /*
            v == 2
            Stack: 6  7  4  2  0

            Nodes in a cycle:
            6 7 4 2
         */
        st.nodes_on_stack.print();
        println!("\t\tnode {} is on stack", v);
        print!("\t\tNodes in a cycle: \n\t\t");
        for node_id in st.nodes_on_stack.iter() {
            print!("{} ", node_id);
            if node_id == v {
                break;
            }
        }
        println!("\n\t\t****************************************************************");
    }

    fn detect_cycle(&mut self, u: usize, st: &mut DetectState) -> bool {
        st.visited[u] = true;
        self.nodes[u].onstack = true;
        // Push u onto the data stack
        st.nodes_on_stack.push(u);

        st.img_cnt += 1;
        self.gen_cycle_image(st.img_cnt, &st.visited);

        let mut cycle_detected = false;
        // recursively visit the adjacent nodes of u, if they have not been visited yet
        for v in 0..self.n {
            if self.matrix_element(u, v) == 0 {
                continue;
            }
            if !st.visited[v] {
                if self.detect_cycle(v, st) {
                    cycle_detected = true;
                    if STOP_DETECTION_AT_FIRST_CYCLE {
                        break;
                    }
                }
            } else if self.nodes[v].onstack {
                let nodes_in_cycle = self.get_num_of_nodes_in_cycle(v, &st.nodes_on_stack);
                if nodes_in_cycle > 0 {
                    /*
                        In an undirected graph,

                        an edge 'n0 -- n2' is represented as two directed edges:

                            n0 -> n2
                            n2 -> n0

                        We should not treat n2 -> n0 and n0 -> n2 as a cycle in an undirected edge.
                        So we need to check it here.
                    */
                    if !self.is_directed && nodes_in_cycle == 2 {
                        continue;
                    }
                    self.print_nodes_in_cycle(v, st);
                    cycle_detected = true;
                    if STOP_DETECTION_AT_FIRST_CYCLE {
                        break;
                    }
                }
            }
        }
        st.nodes_on_stack.pop();
        self.nodes[u].onstack = false;
        cycle_detected
    }

    pub fn has_cycle(&mut self) -> bool {
        let mut cyclic = false;
        let mut st = DetectState {
            visited: vec![false; self.n],
            nodes_on_stack: Stack::new(),
            cycles: 0,
            img_cnt: 0,
        };
        for node in self.nodes.iter_mut() {
            node.onstack = false;
        }
        self.gen_cycle_image(st.img_cnt, &st.visited);

        for u in 0..self.n {
            if !st.visited[u] && self.detect_cycle(u, &mut st) {
                cyclic = true;
                if STOP_DETECTION_AT_FIRST_CYCLE {
                    break;
                }
            }
        }
        cyclic
    }
}
