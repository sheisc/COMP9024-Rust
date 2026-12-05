use std::hint::black_box;
use std::time::Instant;

const ROWS: usize = 1024;
const COLS: usize = 2048;

/*
    img[0][0], img[0][1], ..., img[0][2047],
    img[1][0], img[1][1], ..., img[1][2047],

    ...

    img[1023][0], ....         img[1023][2047]

    (a row-major 2D array, allocated on the heap since 8 MiB is too big for the call stack)
 */
type Image = [[i32; COLS]; ROWS];

/**********************************************************
    Time complexity:

        O(ROWS * COLS)

    Access the image column by column.  (Much slower)

       img[0][0], img[1][0], img[2][0], ...
 **********************************************************/
fn f(img: &mut Image) {
    for col in 0..COLS {
        for row in 0..ROWS {
            img[row][col] = 0;
        }
    }
}

/************************************************************
    Time complexity:

        O(ROWS * COLS)

    Access the image row by row.   (Much faster)

        img[0][0], img[0][1], img[0][2],  ...
 ************************************************************/
fn g(img: &mut Image) {
    for row in 0..ROWS {
        for col in 0..COLS {
            img[row][col] = 0;
        }
    }
}

fn test(func: fn(&mut Image), func_name: &str, img: &mut Image) {
    let from = Instant::now();
    for _ in 0..1000 {
        // black_box() prevents the optimizer from removing the repeated (identical) work
        func(black_box(&mut *img));
        black_box(&*img);
    }
    let us = from.elapsed().as_micros();
    println!("TimeNeeded in {} = {} us", func_name, us);
}

/**************************************************

$ make
$ ./AccessImage

TimeNeeded in F() = ... us     (much larger)
TimeNeeded in G() = ... us
 **************************************************/
fn main() {
    let mut img: Box<Image> = vec![[0i32; COLS]; ROWS]
        .into_boxed_slice()
        .try_into()
        .expect("ROWS rows");
    test(f, "F()", &mut img);
    test(g, "G()", &mut img);
}
