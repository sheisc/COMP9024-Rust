//! Exploring a maze with a data stack (depth-first search).
use std::cell::Cell;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::Command;

use crate::stack::Stack;

const ROWS: usize = 10;
const COLS: usize = 10;

// The state of a position in the maze:
//      NOT_VISITED -> TO_RIGHT -> TO_DOWN -> TO_LEFT -> TO_UP -> FINISHED
// (a bit set, so that ExploreMazeRandomly() can record which directions have been explored)
pub type PositionState = u32;
// This position has not been visited yet
const NOT_VISITED: PositionState = 0;
// go to visit the adjacent rightward position
const TO_RIGHT: PositionState = 1;
// go to visit the adjacent downward position
const TO_DOWN: PositionState = 2;
// go to visit the adjacent leftward position
const TO_LEFT: PositionState = 4;
// go to visit the adjacent upward position
const TO_UP: PositionState = 8;
// We have explored all four directions of the current position
const FINISHED: PositionState = 0x0F;

// Command line
// see https://en.wikipedia.org/wiki/Arrows_(Unicode_block)
const RIGHT_ARROW_UNICODE_STR: &str = "\u{2192}";
const DOWN_ARROW_UNICODE_STR: &str = "\u{2193}";
const LEFT_ARROW_UNICODE_STR: &str = "\u{2190}";
const UP_ARROW_UNICODE_STR: &str = "\u{2191}";

// https://www.fileformat.info/info/unicode/char/1f5fc/index.htm
const TOWER_UNICODE_STR: &str = "\u{1F5FC}";

// Html
const RIGHT_ARROW_HTML: &str = "&#x2192;";
const DOWN_ARROW_HTML: &str = "&#x2193;";
const LEFT_ARROW_HTML: &str = "&#x2190;";
const UP_ARROW_HTML: &str = "&#x2191;";

const TOWER_HTML: &str = "&#128508;";

// The information about a position in the maze
#[derive(Clone, Copy, Default)]
struct PositionInfo {
    // blocked: true;  not blocked: false
    blocked: bool,

    /////////// used when exploring the maze ///////
    // which row
    r: i32,
    // which col
    c: i32,
    // the state of the current position
    state: PositionState,
    // a unicode string, e.g., UP_ARROW_UNICODE_STR
    dir_str: Option<&'static str>,
    dir_str_html: Option<&'static str>,
}

static MAP: [[i32; COLS]; ROWS] = [
    [1, 1, 1, 1, 0, 1, 1, 1, 1, 1],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 1, 1, 1, 0, 1, 0, 0, 1],
    [1, 0, 1, 0, 0, 0, 1, 0, 0, 1],
    [1, 0, 1, 0, 0, 1, 1, 1, 1, 1],
    [1, 0, 1, 1, 1, 0, 0, 0, 0, 0],
    [1, 0, 0, 0, 1, 0, 0, 1, 0, 0],
    [1, 0, 1, 1, 1, 0, 1, 0, 1, 0],
    [1, 0, 0, 0, 0, 0, 1, 1, 1, 0],
    [1, 1, 1, 1, 0, 0, 1, 0, 1, 0],
];

// The data stack holds positions (r, c) in the maze, instead of pointers to PositionInfo.
type Pos = (usize, usize);

// The start position
const START_POS: Pos = (1, 0);

pub struct Maze {
    maze: [[PositionInfo; COLS]; ROWS],
    // For print_maze()
    cnt: i32,
    img_cnt: i64,
}

fn is_legal_position(r: i32, c: i32) -> bool {
    r >= 0 && r < ROWS as i32 && c >= 0 && c < COLS as i32
}

fn is_exit_position(r: i32, c: i32) -> bool {
    is_legal_position(r, c) && r == ROWS as i32 - 2 && c == COLS as i32 - 1
}

impl Maze {
    pub fn new() -> Self {
        let mut m = Maze { maze: [[PositionInfo::default(); COLS]; ROWS], cnt: 0, img_cnt: 0 };
        m.init_maze();
        m
    }

    fn init_maze(&mut self) {
        for r in 0..ROWS {
            for c in 0..COLS {
                self.maze[r][c] = PositionInfo {
                    blocked: MAP[r][c] != 0,
                    r: r as i32,
                    c: c as i32,
                    state: NOT_VISITED,
                    dir_str: None,
                    dir_str_html: None,
                };
            }
        }
        self.cnt = 0;
    }

    fn print_maze(&mut self, step_name: &str) {
        println!("-------------------------  {} {} ----------------------------", step_name, self.cnt);
        self.cnt += 1;

        for r in 0..ROWS {
            for c in 0..COLS {
                let p = &self.maze[r][c];
                if p.blocked {
                    print!("X   ");
                } else if is_exit_position(r as i32, c as i32) {
                    print!("{}   ", TOWER_UNICODE_STR);
                } else if let Some(s) = p.dir_str {
                    print!("{}   ", s);
                } else {
                    print!("    ");
                }
            }
            if r == ROWS - 1 {
                println!();
            } else {
                println!("\n");
            }
        }
        println!("---------------------------------------------------------------\n\n");
        // generate an image
        self.gen_one_image("maze", "images/HtmlMaze", self.img_cnt);
        self.img_cnt += 1;
    }

    /*
        If (r, c) is a legal position, it is not blocked and it has not been explored yet,
        then
            push its position information onto the data stack
     */
    fn push_adjacent_position(&mut self, stack: &mut Stack<Pos>, r: i32, c: i32, init_state: PositionState) {
        if is_legal_position(r, c) {
            let p = &mut self.maze[r as usize][c as usize];
            if !p.blocked && p.state == NOT_VISITED {
                p.state = init_state;
                stack.push((r as usize, c as usize));
            }
        }
    }

    /*
      State transition:

           TO_RIGHT -> TO_DOWN -> TO_LEFT -> TO_UP -> FINISHED
     */
    pub fn explore_maze(&mut self) {
        let mut stack: Stack<Pos> = Stack::new();
        // Initialize the maze
        self.init_maze();

        let step_name = "Step";
        self.print_maze(step_name);
        // Push the start position
        self.maze[START_POS.0][START_POS.1].state = TO_RIGHT;
        stack.push(START_POS);

        while !stack.is_empty() {
            let (pr, pc) = stack.peek();
            let cur = self.maze[pr][pc];
            if is_exit_position(cur.r, cur.c) {
                break;
            }
            let (r, c) = (cur.r, cur.c);
            match cur.state {
                TO_RIGHT => {
                    self.set_dir(pr, pc, Some(RIGHT_ARROW_UNICODE_STR), Some(RIGHT_ARROW_HTML));
                    self.push_adjacent_position(&mut stack, r, c + 1, TO_RIGHT);
                    // When this position becomes the top element on the stack,
                    // we need to go downward.
                    self.maze[pr][pc].state = TO_DOWN;
                }
                TO_DOWN => {
                    self.set_dir(pr, pc, Some(DOWN_ARROW_UNICODE_STR), Some(DOWN_ARROW_HTML));
                    self.push_adjacent_position(&mut stack, r + 1, c, TO_RIGHT);
                    // When this position becomes the top element on the stack,
                    // we need to go leftward.
                    self.maze[pr][pc].state = TO_LEFT;
                }
                TO_LEFT => {
                    self.set_dir(pr, pc, Some(LEFT_ARROW_UNICODE_STR), Some(LEFT_ARROW_HTML));
                    self.push_adjacent_position(&mut stack, r, c - 1, TO_RIGHT);
                    // When this position becomes the top element on the stack,
                    // we need to go upward.
                    self.maze[pr][pc].state = TO_UP;
                }
                TO_UP => {
                    self.set_dir(pr, pc, Some(UP_ARROW_UNICODE_STR), Some(UP_ARROW_HTML));
                    self.push_adjacent_position(&mut stack, r - 1, c, TO_RIGHT);
                    // When this position becomes the top element on the stack,
                    // we have finished all directions.
                    self.maze[pr][pc].state = FINISHED;
                }
                FINISHED => {
                    self.set_dir(pr, pc, None, None);
                    stack.pop();
                }
                _ => {}
            }
            self.print_maze(step_name);
        }

        drop(stack);
        self.print_maze(step_name);
    }

    fn set_dir(&mut self, r: usize, c: usize, s: Option<&'static str>, html: Option<&'static str>) {
        self.maze[r][c].dir_str = s;
        self.maze[r][c].dir_str_html = html;
    }

    /*
        This function returns the next unexplored state randomly and also updates the state
        of the position (r, c).
     */
    #[allow(dead_code)]
    fn next_unexplored_state(&mut self, r: usize, c: usize) -> PositionState {
        let state = self.maze[r][c].state;
        assert!(state != FINISHED);
        // randomly generate an integer x in {0, 1, 2, 3},
        // such that (1 << x) represents a state which has not been explored yet.
        let mut x;
        loop {
            x = random() % 4;
            if ((1 << x) & state) == 0 {
                break;
            }
        }
        let next_state: PositionState = 1 << x;
        self.maze[r][c].state |= next_state;
        next_state
    }

    /*
        Please complete the code in Q1-Q5 (then uncomment the call in main.rs).

    pub fn explore_maze_randomly(&mut self) {
        let mut stack: Stack<Pos> = Stack::new();
        // Initialize the maze
        self.init_maze();
        let step_name = "Random Step";
        self.print_maze(step_name);

        stack.push(START_POS);

        while !stack.is_empty() {
            let (pr, pc) = stack.peek();
            let cur = self.maze[pr][pc];
            if is_exit_position(cur.r, cur.c) {
                break;
            }
            let (r, c) = (cur.r, cur.c);
            let next_state = if cur.state != FINISHED {
                ______Q1______
            } else {
                FINISHED
            };
            //
            match next_state {
                TO_RIGHT => {
                    self.set_dir(pr, pc, Some(RIGHT_ARROW_UNICODE_STR), Some(RIGHT_ARROW_HTML));
                    ______Q2______;
                }
                TO_DOWN => {
                    self.set_dir(pr, pc, Some(DOWN_ARROW_UNICODE_STR), Some(DOWN_ARROW_HTML));
                    ______Q3______;
                }
                TO_LEFT => {
                    self.set_dir(pr, pc, Some(LEFT_ARROW_UNICODE_STR), Some(LEFT_ARROW_HTML));
                    ______Q4______;
                }
                TO_UP => {
                    self.set_dir(pr, pc, Some(UP_ARROW_UNICODE_STR), Some(UP_ARROW_HTML));
                    ______Q5______;
                }
                FINISHED => {
                    self.set_dir(pr, pc, None, None);
                    stack.pop();
                }
                _ => {}
            }
            self.print_maze(step_name);
        }

        drop(stack);
        self.print_maze(step_name);
    }
    */

    ////////////////////////////// Maze2Dot (for visualizing the algorithm) ///////////////////////////////////////

    fn print_html_table(&self, f: &mut impl Write) -> std::io::Result<()> {
        writeln!(f, "<table border=\"0\" cellborder=\"1\" cellspacing=\"0\" cellpadding=\"0\"> ")?;
        for r in 0..ROWS {
            writeln!(f, "<tr> ")?;
            for c in 0..COLS {
                let p = &self.maze[r][c];
                if p.blocked {
                    // Green block
                    writeln!(f, "<td width=\"30\" height=\"30\" bgcolor=\"green\"></td> ")?;
                } else if is_exit_position(r as i32, c as i32) {
                    writeln!(f, "<td width=\"30\" height=\"30\">{}</td> ", TOWER_HTML)?;
                } else if let Some(h) = p.dir_str_html {
                    writeln!(f, "<td width=\"30\" height=\"30\">{}</td> ", h)?;
                } else {
                    writeln!(f, "<td width=\"30\" height=\"30\" bgcolor=\"white\"></td> ")?;
                }
            }
            writeln!(f, "</tr> ")?;
        }
        writeln!(f, "</table> ")
    }

    // Dot Files
    fn maze_to_dot(&self, file_path: &str, graph_name: &str) {
        let Ok(file) = File::create(file_path) else { return };
        let mut f = BufWriter::new(file);
        let _ = (|| -> std::io::Result<()> {
            writeln!(f, "digraph {} {{ ", graph_name)?;
            writeln!(f, "Maze [shape=none, margin=0, label=< ")?;
            self.print_html_table(&mut f)?;
            writeln!(f, "  >]; ")?;
            writeln!(f, "}} ")
        })();
    }

    pub fn gen_one_image(&self, graph_name: &str, file_name: &str, seq_no: i64) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

        self.maze_to_dot(&dot_file_name, graph_name);

        let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
        // Execute the command in a child process (fork() + exec() on Linux), like system()
        let _ = Command::new("sh").arg("-c").arg(command).status();
    }
}

////////////////////////////// A tiny pseudo-random number generator (std only) //////////////////////////////

thread_local! {
    static RNG_STATE: Cell<u64> = const { Cell::new(0x2545F4914F6CDD1D) };
}

// Like srandom(): seed the generator
pub fn srandom(seed: u64) {
    RNG_STATE.with(|s| s.set(seed | 1));
}

// Like random(): return a non-negative pseudo-random integer (xorshift64*)
#[allow(dead_code)]
pub fn random() -> u32 {
    RNG_STATE.with(|s| {
        let mut x = s.get();
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        s.set(x);
        (x.wrapping_mul(0x2545F4914F6CDD1D) >> 33) as u32
    })
}
