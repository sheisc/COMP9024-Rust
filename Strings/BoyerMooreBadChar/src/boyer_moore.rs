use crate::array2dot::array_gen_one_image;

pub const NUM_OF_CHARS: usize = 256;

/// Generates the visualization images and holds the image counter
/// (a static variable in the C version).
pub struct BoyerMoore {
    img_count: i64,
    last_occurrences: [i64; NUM_OF_CHARS],
}

/*
    A bad char is a character in the text which has caused a mismatch
    at the current position.
 */

fn init_last_occurrences(pattern: &[u8], last_occurrences: &mut [i64; NUM_OF_CHARS]) {
    last_occurrences.fill(-1);
    for (i, &c) in pattern.iter().enumerate() {
        // save the last occurrence of a character in the pattern
        last_occurrences[c as usize] = i as i64;
    }
}

impl BoyerMoore {
    pub fn new() -> Self {
        BoyerMoore { img_count: 0, last_occurrences: [-1; NUM_OF_CHARS] }
    }

    fn gen_image(&mut self, pattern: &[u8], text: &[u8], j: i64, i: i64) {
        array_gen_one_image(
            "BoyerMooreBadChar",
            "images/BoyerMooreBadChar",
            self.img_count,
            &self.last_occurrences,
            pattern,
            text,
            j,
            i,
        );
        self.img_count += 1;
    }

    pub fn boyer_moore_bad_char(&mut self, pattern: &str, text: &str) {
        let (pat, txt) = (pattern.as_bytes(), text.as_bytes());
        let n = txt.len() as i64;
        let m = pat.len() as i64;
        // index i for traversing the text
        let mut i: i64 = 0;

        assert!(m > 0 && n > 0);

        init_last_occurrences(pat, &mut self.last_occurrences);

        while i <= n - m {
            // index j for traversing the pattern from right to left
            let mut j = m - 1;

            self.gen_image(pat, txt, j, i);

            while j >= 0 && pat[j as usize] == txt[(i + j) as usize] {
                j -= 1;
                self.gen_image(pat, txt, j, i);
            }

            if j < 0 {
                // Found one
                println!("{} found at index {} in {}", pattern, i, text);
                if i + m < n {
                    // make sure text[i+m] is a legal access, not out-of-bound.
                    let bad_char = txt[(i + m) as usize];
                    let shift_val = m - self.last_occurrences[bad_char as usize];
                    i += shift_val;
                } else {
                    i += 1;
                }
            } else {
                let bad_char = txt[(i + j) as usize];
                let last_index = self.last_occurrences[bad_char as usize];
                if j > last_index {
                    /*
                    (1)
                        The last occurrence of the badChar b is on the left side of pattern[j]
                        in the pattern.


                                            j
                        pattern:      . b . a . . .

                           text:  . . . . . b . . .
                                      i

                    (2) lastIndex == -1

                        the badChar b does not exist in the pattern.
                     */
                    let shift_val = j - last_index;
                    i += shift_val;
                } else {
                    /*
                        The last occurrence of the badChar b is NOT on the left side of pattern[j]
                        in the pattern.

                                            j
                        pattern:      . . . a . . b . .

                           text:  . . . . . b . . b . .
                                      i
                     */
                    i += 1;
                }
            }
        }
    }
}
