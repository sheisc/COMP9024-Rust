use crate::array2dot::array_gen_one_image;

/// Holds the image counter (a static variable in the C version).
pub struct Kmp {
    img_count: i64,
}

/*
    LPPS: the Longest Proper Prefix (also a Suffix).

    lppsArr[i] is the length of the longest proper prefix of pattern[0..i]
    which is also a suffix of pattern[0..i].
 */
fn init_lpps_array(pattern: &[u8], lpps_arr: &mut [i64]) {
    let m = pattern.len();
    /*
        Base case:

            The empty string "" (with a length of 0) is the LPPS of pattern[0 .. 0].
     */
    lpps_arr[0] = 0;

    let mut i = 1;
    let mut len = 0usize;
    while i < m {
        /*
            We have
                lppsArr[i-1] == len

            pattern[0 .. len-1] == pattern[i-len .. i-1]
         */
        if pattern[len] == pattern[i] {
            /*
                pattern[0 .. len] == pattern[i-len .. i]
             */
            lpps_arr[i] = (len + 1) as i64;
            len += 1;
            i += 1;
        } else if len > 0 {
            /*
                Since lppsArr[i-1] == len,
                pattern[0 .. len-1] is the LPPS of pattern[0 .. i-1].

                Try a shorter proper prefix of pattern[0 .. i-1].
             */
            len = lpps_arr[len - 1] as usize;
        } else {
            // no shorter one, only "" left.
            lpps_arr[i] = 0;
            i += 1;
        }
    }
}

/*
    Test whether pattern[0..j] is a LPPS of pattern[0..i].

    LPPS: the Longest Proper Prefix (also a Suffix)
 */
#[allow(dead_code)]
fn is_lpps(pattern: &[u8], i: usize, j: usize) -> bool {
    assert!(i > j);
    (0..=j).all(|k| pattern[i - (j - k)] == pattern[k])
}

/*
    Naive method in calculating the length of the longest proper prefix (also a suffix).
 */
#[allow(dead_code)]
pub fn init_lpps_array_v2(pattern: &[u8], lpps_arr: &mut [i64]) {
    lpps_arr[0] = 0;
    for i in 1..pattern.len() {
        lpps_arr[i] = 0;
        // Test each possible prefix:
        for j in (0..i).rev() {
            if is_lpps(pattern, i, j) {
                // j+1 is the length of pattern[0..j]
                lpps_arr[i] = (j + 1) as i64;
                break;
            }
        }
    }
}

impl Kmp {
    pub fn new() -> Self {
        Kmp { img_count: 0 }
    }

    fn gen_image(&mut self, lpps_arr: &[i64], pattern: &[u8], text: &[u8], j: i64, i: i64) {
        array_gen_one_image("KMP", "images/KMP", self.img_count, lpps_arr, pattern, text, j, i);
        self.img_count += 1;
    }

    /*
        Search the pattern in the text.
     */
    pub fn kmp_search(&mut self, pattern: &str, text: &str) {
        let (pat, txt) = (pattern.as_bytes(), text.as_bytes());
        let m = pat.len() as i64;
        let n = txt.len() as i64;
        assert!(m > 0 && n > 0);

        let mut lpps_arr = vec![0i64; m as usize];
        init_lpps_array(pat, &mut lpps_arr);

        let (mut i, mut j) = (0i64, 0i64);

        while i < n {
            self.gen_image(&lpps_arr, pat, txt, j, i);

            if pat[j as usize] == txt[i as usize] {
                i += 1;
                j += 1;
                if j == m {
                    self.gen_image(&lpps_arr, pat, txt, j, i);

                    println!("{} found in {} at index {}", pattern, text, i - m);
                    j = lpps_arr[(m - 1) as usize];
                }
            } else if j > 0 {
                // try the second longest proper prefix (also a suffix)
                j = lpps_arr[(j - 1) as usize];
            } else {
                i += 1;
            }
        }
    }
}
