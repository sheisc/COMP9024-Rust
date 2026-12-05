use crate::stack::Stack;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::process::Command;

const ROWS: usize = 10;
const COLS: usize = 10;

// The state of a position in the maze:
//      NOT_VISITED -> TO_RIGHT -> TO_DOWN -> TO_LEFT -> TO_UP -> FINISHED
// (bit flags, so that ExploreMazeRandomly() can record which directions have been explored)
type PositionState = u32;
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
// We have explored all four directions of the current position,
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
// see https://en.wikipedia.org/wiki/Arrows_(Unicode_block)
const RIGHT_ARROW_HTML: &str = "&#x2192;";
const DOWN_ARROW_HTML: &str = "&#x2193;";
const LEFT_ARROW_HTML: &str = "&#x2190;";
const UP_ARROW_HTML: &str = "&#x2191;";

// https://www.fileformat.info/info/unicode/char/1f5fc/index.htm
const TOWER_HTML: &str = "&#128508;";

// The information about a position in the maze
#[derive(Clone, Copy, Default)]
struct PositionInfo {
    // blocked:  true
    // not blocked: false
    blocked: bool,

    /////////// used when exploring the maze ///////
    // which row
    r: usize,
    // which col
    c: usize,
    // the state of the current position
    state: PositionState,
    // points to a unicode string, e.g., UP_ARROW_UNICODE_STR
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

// the start position: maze[1][0]
const START_POS: (usize, usize) = (1, 0);

pub struct Maze {
    maze: [[PositionInfo; COLS]; ROWS],
    // For print_maze()
    cnt: i32,
    img_cnt: i64,
}

fn is_legal_position(r: i64, c: i64) -> bool {
    r >= 0 && r < ROWS as i64 && c >= 0 && c < COLS as i64
}

fn is_exit_position(r: i64, c: i64) -> bool {
    if is_legal_position(r, c) {
        r == ROWS as i64 - 2 && c == COLS as i64 - 1
    } else {
        false
    }
}

impl Maze {
    pub fn new() -> Self {
        let mut m = Maze {
            maze: [[PositionInfo::default(); COLS]; ROWS],
            cnt: 0,
            img_cnt: 0,
        };
        m.init_maze();
        m
    }

    fn init_maze(&mut self) {
        for r in 0..ROWS {
            for c in 0..COLS {
                self.maze[r][c] = PositionInfo {
                    blocked: MAP[r][c] != 0,
                    r,
                    c,
                    state: NOT_VISITED,
                    dir_str: None,
                    dir_str_html: None,
                };
            }
        }
        self.cnt = 0;
    }

    fn print_maze(&mut self, step_name: &str) {
        println!(
            "-------------------------  {} {} ----------------------------",
            step_name, self.cnt
        );
        self.cnt += 1;

        let mut out = String::new();
        for r in 0..ROWS {
            for c in 0..COLS {
                let pos = &self.maze[r][c];
                if pos.blocked {
                    out.push_str("X   ");
                } else if is_exit_position(r as i64, c as i64) {
                    out.push_str(TOWER_UNICODE_STR);
                    out.push_str("   ");
                } else if let Some(s) = pos.dir_str {
                    out.push_str(s);
                    out.push_str("   ");
                } else {
                    out.push_str("    ");
                }
            }
            if r == ROWS - 1 {
                out.push('\n');
            } else {
                out.push_str("\n\n");
            }
        }
        print!("{}", out);
        print!("---------------------------------------------------------------\n\n\n");
        // generate an image
        self.gen_one_image("maze", "images/HtmlMaze", self.img_cnt);
        self.img_cnt += 1;
    }

    /*
        If (r, c) is a legal position, it is not blocked and it has not been explored yet,
        then
            push its position information onto the data stack
     */
    fn push_adjacent_position(&mut self, stack: &mut Stack, r: i64, c: i64, init_state: PositionState) {
        if is_legal_position(r, c) {
            let pos = &mut self.maze[r as usize][c as usize];
            if !pos.blocked && pos.state == NOT_VISITED {
                pos.state = init_state;
                stack.push((r as usize, c as usize));
            }
        }
    }

    /*
      State transition:

           TO_RIGHT -> TO_DOWN -> TO_LEFT -> TO_UP -> FINISHED
     */
    pub fn explore_maze(&mut self) {
        let mut stack = Stack::new();
        // Initialize the maze
        self.init_maze();

        let step_name = "Step";
        self.print_maze(step_name);
        // Push the start position
        self.maze[START_POS.0][START_POS.1].state = TO_RIGHT;
        stack.push(START_POS);

        while !stack.is_empty() {
            let (pr, pc) = stack.peek();
            let (r, c) = (self.maze[pr][pc].r as i64, self.maze[pr][pc].c as i64);
            if is_exit_position(r, c) {
                break;
            }
            match self.maze[pr][pc].state {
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

        // ReleaseStack()
        drop(stack);
        self.print_maze(step_name);
    }

    fn set_dir(&mut self, r: usize, c: usize, s: Option<&'static str>, html: Option<&'static str>) {
        self.maze[r][c].dir_str = s;
        self.maze[r][c].dir_str_html = html;
    }

    /*
    // This function returns the next unexplored state randomly and also updates the state of (r, c).
    fn next_unexplored_state(&mut self, r: usize, c: usize) -> PositionState {
        let state = self.maze[r][c].state;
        assert!(state != FINISHED);
        // randomly generate an integer x in {0, 1, 2, 3},
        // such that (1 << x) represents a state which has not been explored yet.
        let mut x;
        loop {
            x = crate::random::random() % 4;
            if ((1 << x) & state) == 0 {
                break;
            }
        }
        let next_state: PositionState = 1 << x;
        self.maze[r][c].state |= next_state;
        next_state
    }

    // Explore the maze, choosing the order of the four directions randomly.
    // Please complete the code in Q1-Q5 (then uncomment the call in main.rs).
    pub fn explore_maze_randomly(&mut self) {
        let mut stack = Stack::new();
        // Initialize the maze
        self.init_maze();
        let step_name = "Random Step";
        self.print_maze(step_name);

        // the start position's state is NOT_VISITED
        stack.push(START_POS);

        while !stack.is_empty() {
            let (pr, pc) = stack.peek();
            let (r, c) = (pr as i64, pc as i64);
            if is_exit_position(r, c) {
                break;
            }
            let next_state = if self.maze[pr][pc].state != FINISHED {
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

    fn print_html_table(&self, f: &mut impl Write) -> io::Result<()> {
        writeln!(f, "<table border=\"0\" cellborder=\"1\" cellspacing=\"0\" cellpadding=\"0\"> ")?;
        for r in 0..ROWS {
            writeln!(f, "<tr> ")?;
            for c in 0..COLS {
                let pos = &self.maze[r][c];
                if pos.blocked {
                    // Green block
                    writeln!(f, "<td width=\"30\" height=\"30\" bgcolor=\"green\"></td> ")?;
                } else if is_exit_position(r as i64, c as i64) {
                    writeln!(f, "<td width=\"30\" height=\"30\">{}</td> ", TOWER_HTML)?;
                } else if let Some(html) = pos.dir_str_html {
                    writeln!(f, "<td width=\"30\" height=\"30\">{}</td> ", html)?;
                } else {
                    writeln!(f, "<td width=\"30\" height=\"30\" bgcolor=\"white\"></td> ")?;
                }
            }
            writeln!(f, "</tr> ")?;
        }
        writeln!(f, "</table> ")
    }

    /*
        Dot Files
     */
    fn to_dot(&self, file_path: &str, graph_name: &str, _display_visited: bool) -> io::Result<()> {
        let mut f = BufWriter::new(File::create(file_path)?);
        writeln!(f, "digraph {} {{ ", graph_name)?;
        writeln!(f, "Maze [shape=none, margin=0, label=< ")?;

        self.print_html_table(&mut f)?;

        writeln!(f, "  >]; ")?;
        writeln!(f, "}} ")?;
        f.flush()
    }

    fn gen_one_image(&self, graph_name: &str, file_name: &str, seq_no: i64) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

        let _ = self.to_dot(&dot_file_name, graph_name, true);

        let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
        // Execute the command in a child process (fork() + exec() on Linux), like system()
        let _ = Command::new("sh").arg("-c").arg(&command).status();
    }
}
