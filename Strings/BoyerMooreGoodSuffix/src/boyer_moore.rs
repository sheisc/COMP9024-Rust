use crate::array2dot::array_gen_one_image;

/// Holds the image counter (a static variable in the C version).
pub struct BoyerMoore {
    img_count: i64,
}

/*
    Only use longestBP[0 .. m-1].

    longestBP stands for the longest border position.
 */
fn preprocess_longest_bp(shift_table: &mut [i64], longest_bp: &mut [i64], pattern: &[u8], m: i64) {
    let mut i = m - 1;
    let mut j = m;

    //longestBP[m-1] = m;
    longest_bp[i as usize] = j;

    while i > 0 {
        assert!(j > i);
        /*
            We already know longestBP[i] == j.
            Based on this, we want to calculate longestBP[i-1].
         */
        if pattern[(i - 1) as usize] == pattern[(j - 1) as usize] {
            // pattern[j-1 .. m-1] is the longest border of pattern[i-1 .. m-1]
            longest_bp[(i - 1) as usize] = j - 1;
            i -= 1;
            j -= 1;
        } else {
            // Case 1 found
            if shift_table[j as usize] == 0 {
                /*
                    When a mismatch occurs at index (j-1),
                    shiftTable[j] will be used to skip characters in the Boyer-Moore algorithm.
                 */
                shift_table[j as usize] = j - i;
            }
            if j != m {
                /*
                    Try the second longest border
                 */
                j = longest_bp[j as usize];
            } else {
                // no shorter border than the empty string ""
                longest_bp[(i - 1) as usize] = m;
                i -= 1;
            }
        }
    }
}

fn preprocess_case2_and_case3(shift_table: &mut [i64], longest_bp: &[i64], m: i64) {
    let mut j = longest_bp[0];

    for k in 0..=m {
        if shift_table[k as usize] == 0 {
            shift_table[k as usize] = j;
        }
        if k < m && k == j {
            // If we comment the following line, it will lead to unnecessary comparisons.
            j = longest_bp[j as usize];
        }
    }
}

impl BoyerMoore {
    pub fn new() -> Self {
        BoyerMoore { img_count: 0 }
    }

    #[allow(clippy::too_many_arguments)]
    fn gen_image(&mut self, shift_table: &[i64], longest_bp: &[i64], pattern: &[u8], text: &[u8], j: i64, i: i64) {
        array_gen_one_image(
            "BoyerMooreGoodSuffix",
            "images/BoyerMooreGoodSuffix",
            self.img_count,
            shift_table,
            longest_bp,
            pattern,
            text,
            j,
            i,
        );
        self.img_count += 1;
    }

    pub fn boyer_moore_good_suffix(&mut self, pattern: &str, text: &str) {
        let (pat, txt) = (pattern.as_bytes(), text.as_bytes());
        let mut i: i64 = 0;
        let m = pat.len() as i64;
        let n = txt.len() as i64;

        assert!(m > 0 && n > 0);
        /*
            A border is a substring that is both a proper prefix and a proper suffix.

            longestBP[i]

                contains the index of the longest border of pattern[i .. m-1].
         */
        let mut longest_bp = vec![0i64; (m + 1) as usize];
        /*
            shiftTable[i]

                contains the distance pattern will shift if mismatch occur at position i-1
         */
        let mut shift_table = vec![0i64; (m + 1) as usize];
        // (in C, j == m + 1 here, after the initialization loop)
        let mut j = m + 1;

        preprocess_longest_bp(&mut shift_table, &mut longest_bp, pat, m);

        self.gen_image(&shift_table, &longest_bp, pat, txt, j, i);

        preprocess_case2_and_case3(&mut shift_table, &longest_bp, m);

        while i <= n - m {
            j = m - 1;

            self.gen_image(&shift_table, &longest_bp, pat, txt, j, i);

            while j >= 0 && pat[j as usize] == txt[(i + j) as usize] {
                j -= 1;
                self.gen_image(&shift_table, &longest_bp, pat, txt, j, i);
            }

            if j < 0 {
                println!("{} found at index {} in {}", pattern, i, text);
                i += shift_table[0];
            } else {
                i += shift_table[(j + 1) as usize];
            }
        }
    }
}
