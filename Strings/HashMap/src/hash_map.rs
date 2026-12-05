use std::fs::File;
use std::io::{self, Write};
use std::process::Command;

pub type HashMapKeyTy = String;
pub type HashMapValueTy = String;

const BUCKET_COUNT: usize = 2;

const LOAD_FACTOR_THRESHOLD: f64 = 0.75;

struct BucketEntry {
    key: HashMapKeyTy,
    value: HashMapValueTy,
    next: Option<Box<BucketEntry>>,
}

pub struct HashMap {
    /*
                             ------------------------
                                buckets[capacity-1]    ---->  BucketEntry  ----> ....   ---> BucketEntry
                                buckets[capacity-2]
                                     ...
            buckets   ---->     buckets[0]             ---->  BucketEntry  ----> ....   ---> BucketEntry
                             ------------------------
                              Vec of (optional) boxed linked lists on the heap
     */
    buckets: Vec<Option<Box<BucketEntry>>>,
    // the number of slots/buckets in the HashMap (== buckets.len())
    capacity: usize,
    // the number of key-value pairs in the HashMap
    n: usize,
}

/////////////////////////////// Both key and value are strings ///////////////////////////////////////////////

fn key_to_string(key: &str) -> &str {
    key
}

/*
    For more about hash functions, please refer to

        https://cseweb.ucsd.edu/~kube/cls/100/Lectures/lec16/lec16.html
 */
fn get_hash(key: &str) -> u32 {
    key.bytes().fold(0u32, |sum, b| sum.wrapping_add(b as u32))
}

///////////////////////////////////////////////////////////////////////////////////

impl BucketEntry {
    fn new(key: &str, value: &str) -> Box<Self> {
        // Copy key and value (heap space is allocated by String).
        Box::new(BucketEntry { key: key.to_string(), value: value.to_string(), next: None })
    }
}

impl Default for HashMap {
    fn default() -> Self {
        Self::new()
    }
}

impl HashMap {
    pub fn new() -> Self {
        let mut buckets = Vec::with_capacity(BUCKET_COUNT);
        buckets.resize_with(BUCKET_COUNT, || None);
        HashMap { buckets, capacity: BUCKET_COUNT, n: 0 }
    }

    fn index_of(&self, key: &str) -> usize {
        (get_hash(key) % self.capacity as u32) as usize
    }

    fn resize(&mut self) {
        let new_capacity = self.capacity * 2;
        assert!(new_capacity > self.capacity);
        let mut new_buckets: Vec<Option<Box<BucketEntry>>> = Vec::with_capacity(new_capacity);
        new_buckets.resize_with(new_capacity, || None);

        // move the existing bucket entries
        for bucket in self.buckets.iter_mut() {
            let mut current = bucket.take();
            while let Some(mut tmp) = current {
                // rehash the element into a larger table.
                let index = (get_hash(&tmp.key) % new_capacity as u32) as usize;
                current = tmp.next.take();
                // insert the BucketEntry at the head of the linked list pointed to by newBuckets[index]
                tmp.next = new_buckets[index].take();
                new_buckets[index] = Some(tmp);
            }
        }
        // the old buckets are released when replaced
        self.buckets = new_buckets;
        self.capacity = new_capacity;
    }

    pub fn load_factor(&self) -> f64 {
        assert!(self.capacity > 0);
        self.n as f64 / self.capacity as f64
    }

    /// insert or update a key-value pair in a HashMap
    pub fn put(&mut self, key: &str, value: &str) {
        let index = self.index_of(key);
        let mut current = self.buckets[index].as_deref_mut();

        // Update the value if its key already exists
        while let Some(entry) = current {
            if entry.key == key {
                // The old value is released and the new one copied
                entry.value = value.to_string();
                return;
            }
            current = entry.next.as_deref_mut();
        }

        // Add a key-value pair
        let mut entry = BucketEntry::new(key, value);
        // add the entry at the front of the bucket
        entry.next = self.buckets[index].take();
        self.buckets[index] = Some(entry);
        // increase the number of key-value pairs
        self.n += 1;

        // Test whether we need to resize the HashMap for better performance
        if self.load_factor() >= LOAD_FACTOR_THRESHOLD {
            self.resize();
        }
    }

    /// get the value associated with a key
    pub fn get(&self, key: &str) -> Option<&str> {
        let mut current = self.buckets[self.index_of(key)].as_deref();
        while let Some(entry) = current {
            if entry.key == key {
                return Some(&entry.value);
            }
            current = entry.next.as_deref();
        }
        // Not found
        None
    }

    /// delete a key-value pair
    pub fn delete(&mut self, key: &str) {
        let index = self.index_of(key);
        // `link` plays the role of "prev->next" (or buckets[index] for the first element)
        let mut link = &mut self.buckets[index];
        loop {
            match link {
                None => return,
                Some(entry) if entry.key == key => {
                    let next = entry.next.take();
                    // the removed entry is released here
                    *link = next;
                    // decrease the number of key-value pairs
                    self.n -= 1;
                    return;
                }
                Some(entry) => link = &mut entry.next,
            }
        }
    }

    //////////////////////////// HashMap2Dot ////////////////////////////////////////

    pub fn gen_one_image(&self, graph_name: &str, file_name: &str, seq_no: i64) {
        let dot_file_name = format!("{}_{:04}.dot", file_name, seq_no);
        let png_file_name = format!("{}_{:04}.png", file_name, seq_no);

        self.to_dot(&dot_file_name, graph_name);

        let command = format!("dot -T png {} -o {}", dot_file_name, png_file_name);
        // Execute the command in a child process (fork() + exec() on Linux)
        let _ = Command::new("sh").arg("-c").arg(&command).status();
    }

    /*
        digraph OurHashMap {
        "HashMap_c=8_n=3"
        "HashMap_c=8_n=3" -> {"ear"} [label="0"]
        "HashMap_c=8_n=3" -> {"apply"} [label="6"]
        "apply" -> {"ape"}
        }
     */
    /// Save the HashMap in a *.dot file
    pub fn to_dot(&self, file_path: &str, graph_name: &str) {
        let write = || -> io::Result<()> {
            let mut dot = io::BufWriter::new(File::create(file_path)?);
            let edge_connector_str = "->";
            writeln!(dot, "digraph {} {{", graph_name)?;
            // Node for the whole HashMap
            writeln!(dot, "\"HashMap_c={}_n={}\"", self.capacity, self.n)?;
            for (i, bucket) in self.buckets.iter().enumerate() {
                if let Some(head) = bucket {
                    writeln!(
                        dot,
                        "\"HashMap_c={}_n={}\" {} {{\"{}\"}} [label=\"{}\"]",
                        self.capacity,
                        self.n,
                        edge_connector_str,
                        key_to_string(&head.key),
                        i
                    )?;
                    let mut current: &BucketEntry = head;
                    while let Some(next) = current.next.as_deref() {
                        writeln!(
                            dot,
                            "\"{}\" {} {{\"{}\"}}",
                            key_to_string(&current.key),
                            edge_connector_str,
                            key_to_string(&next.key)
                        )?;
                        current = next;
                    }
                }
            }
            writeln!(dot, "}}")?;
            dot.flush()
        };
        let _ = write();
    }
}

impl Drop for HashMap {
    // Release the elements in each bucket iteratively (avoids deep recursion on long chains)
    fn drop(&mut self) {
        for bucket in self.buckets.iter_mut() {
            let mut current = bucket.take();
            while let Some(mut tmp) = current {
                current = tmp.next.take();
            }
        }
    }
}
