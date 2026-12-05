//! LFU (Least Frequently Used) cache: doubly linked lists + hashtable.
//!
//! The C version uses intrusive doubly linked lists (struct ListHead + container_of).
//! In safe Rust we keep the same structure, but nodes live in arenas (Vec) and the
//! prev/next "pointers" are indices into those arenas.
//!
//!   lfuList (ascending order of frequency)
//!     LfuNode(freq=1) <-> LfuNode(freq=2) <-> ...
//!        |                   |
//!     listWithSameFreq     listWithSameFreq      (most recently used at the front)
//!     Item <-> Item        Item <-> ...
//!
//! Each ItemNode is also in a hashtable bucket, so that get()/put() find a key quickly.

type Link = Option<usize>;

/// ItemNode, which is in both a hashtable bucket and the listWithSameFreq
struct ItemNode {
    key: i64,
    value: i64,
    freq: i64, // access frequency, increase by 1 after put() and get()
    prev: Link, // links in the list which has nodes with the same frequency
    next: Link,
    lfu_node: usize, // the Lfu node which contains the listWithSameFreq
}

/// Node in the Lfu list
struct LfuNode {
    prev: Link, // to form the Lfu List, in ascending order of frequency
    next: Link,
    head: Link, // the list with the same frequency
    tail: Link,
    n: i64, // number of nodes in listWithSameFreq
    freq: i64,
}

/// LfuCache: Doubly linked list + Hashtable
pub struct LfuCache {
    capacity: i64,    // the capacity of the LfuCache
    num_of_keys: i64, // the current number of keys stored in the LfuCache
    lfu_head: Link,   // the least frequently used list
    lfu_tail: Link,
    buckets: Vec<Vec<usize>>, // buckets of the hashtable (item indices). TBD: size by load factor.
    items: Vec<Option<ItemNode>>,
    free_items: Vec<usize>,
    lfu_nodes: Vec<Option<LfuNode>>,
    free_lfu_nodes: Vec<usize>,
}

// TBD: a better hash function needed
fn get_hash_value(key: i64) -> i64 {
    key
}

impl LfuCache {
    /// Create the LfuCache: doubly linked list + hashtable
    pub fn new(capacity: i64) -> Self {
        assert!(capacity > 0);
        LfuCache {
            capacity,
            num_of_keys: 0,
            lfu_head: None,
            lfu_tail: None,
            buckets: vec![Vec::new(); capacity as usize],
            items: Vec::new(),
            free_items: Vec::new(),
            lfu_nodes: Vec::new(),
            free_lfu_nodes: Vec::new(),
        }
    }

    fn item(&self, i: usize) -> &ItemNode {
        self.items[i].as_ref().unwrap()
    }
    fn item_mut(&mut self, i: usize) -> &mut ItemNode {
        self.items[i].as_mut().unwrap()
    }
    fn lfu(&self, i: usize) -> &LfuNode {
        self.lfu_nodes[i].as_ref().unwrap()
    }
    fn lfu_mut(&mut self, i: usize) -> &mut LfuNode {
        self.lfu_nodes[i].as_mut().unwrap()
    }

    fn bucket_index(&self, key: i64) -> usize {
        get_hash_value(key).rem_euclid(self.capacity) as usize
    }

    /// Create a LfuNode, which is a node in the lfuList.
    /// Each lfuNode itself has a list which contains the ItemNodes with the same access frequency.
    fn create_lfu_node(&mut self, freq: i64) -> usize {
        let node = LfuNode { prev: None, next: None, head: None, tail: None, n: 0, freq };
        if let Some(i) = self.free_lfu_nodes.pop() {
            self.lfu_nodes[i] = Some(node);
            i
        } else {
            self.lfu_nodes.push(Some(node));
            self.lfu_nodes.len() - 1
        }
    }

    fn free_lfu_node(&mut self, i: usize) {
        self.lfu_nodes[i] = None;
        self.free_lfu_nodes.push(i);
    }

    /// Insert LfuNode `l` between `prev` and `next` in the lfuList.
    fn insert_lfu_node(&mut self, prev: Link, l: usize, next: Link) {
        self.lfu_mut(l).prev = prev;
        self.lfu_mut(l).next = next;
        match prev {
            Some(p) => self.lfu_mut(p).next = Some(l),
            None => self.lfu_head = Some(l),
        }
        match next {
            Some(n) => self.lfu_mut(n).prev = Some(l),
            None => self.lfu_tail = Some(l),
        }
    }

    /// Remove LfuNode `l` from the lfuList.
    fn remove_lfu_node(&mut self, l: usize) {
        let (prev, next) = (self.lfu(l).prev, self.lfu(l).next);
        match prev {
            Some(p) => self.lfu_mut(p).next = next,
            None => self.lfu_head = next,
        }
        match next {
            Some(n) => self.lfu_mut(n).prev = prev,
            None => self.lfu_tail = prev,
        }
    }

    /// Insert item `it` at the front of the listWithSameFreq of LfuNode `l`.
    fn add_item_to_front(&mut self, l: usize, it: usize) {
        let old_head = self.lfu(l).head;
        {
            let item = self.item_mut(it);
            item.prev = None;
            item.next = old_head;
            item.lfu_node = l;
        }
        match old_head {
            Some(h) => self.item_mut(h).prev = Some(it),
            None => self.lfu_mut(l).tail = Some(it),
        }
        self.lfu_mut(l).head = Some(it);
    }

    /// Remove item `it` from its listWithSameFreq.
    fn remove_item_from_freq_list(&mut self, it: usize) {
        let (prev, next, l) = {
            let item = self.item(it);
            (item.prev, item.next, item.lfu_node)
        };
        match prev {
            Some(p) => self.item_mut(p).next = next,
            None => self.lfu_mut(l).head = next,
        }
        match next {
            Some(n) => self.item_mut(n).prev = prev,
            None => self.lfu_mut(l).tail = prev,
        }
    }

    /// Add a new ItemNode into the LfuCache.
    /// (1) Insert it at the front of the listWithSameFreq where freq is 1.
    /// (2) Insert it at the front of its corresponding hashtable bucket.
    fn add_new_item_node(&mut self, key: i64, value: i64, l: usize) {
        let node = ItemNode { key, value, freq: 1, prev: None, next: None, lfu_node: l };
        let it = if let Some(i) = self.free_items.pop() {
            self.items[i] = Some(node);
            i
        } else {
            self.items.push(Some(node));
            self.items.len() - 1
        };
        self.add_item_to_front(l, it);
        self.lfu_mut(l).n += 1;
        assert!(self.lfu(l).freq == 1);
        let b = self.bucket_index(key);
        self.buckets[b].insert(0, it);
        self.num_of_keys += 1;
    }

    /// Increase the access frequency of `cur` by 1.
    /// Remove it from its current listWithSameFreq.
    /// Move it to the listWithSameFreq which has the frequency (old freq of cur + 1).
    /// Create a new LfuNode if needed.
    fn update_lfu_list(&mut self, cur: usize) {
        let cur_lfu = self.item(cur).lfu_node;
        let next_lfu = self.lfu(cur_lfu).next;

        self.item_mut(cur).freq += 1;
        let freq = self.item(cur).freq;
        self.remove_item_from_freq_list(cur);
        self.lfu_mut(cur_lfu).n -= 1;
        if self.lfu(cur_lfu).n == 0 {
            self.remove_lfu_node(cur_lfu);
            self.free_lfu_node(cur_lfu);
        }

        match next_lfu {
            Some(nl) if self.lfu(nl).freq == freq => {
                self.add_item_to_front(nl, cur);
                self.lfu_mut(nl).n += 1;
            }
            _ => {
                let new_lfu = self.create_lfu_node(freq);
                self.add_item_to_front(new_lfu, cur);
                self.lfu_mut(new_lfu).n += 1;
                match next_lfu {
                    Some(nl) => {
                        let prev = self.lfu(nl).prev;
                        self.insert_lfu_node(prev, new_lfu, Some(nl));
                    }
                    None => {
                        let tail = self.lfu_tail;
                        self.insert_lfu_node(tail, new_lfu, None);
                    }
                }
            }
        }
    }

    /// Remove one ItemNode from the cache.
    /// (1) Remove it from the listWithSameFreq.
    /// (2) Remove it from the hashtable bucket.
    fn remove_one_key_from_cache(&mut self) {
        // the first LfuNode in the lfuList, in ascending order by frequency
        let l = self.lfu_head.expect("lfuList is empty");
        // the last item in the list with the same frequency (least recently used)
        let it = self.lfu(l).tail.expect("empty listWithSameFreq");

        let b = self.bucket_index(self.item(it).key);
        self.buckets[b].retain(|&x| x != it);
        self.remove_item_from_freq_list(it);
        self.lfu_mut(l).n -= 1;
        if self.lfu(l).n == 0 {
            self.remove_lfu_node(l);
            self.free_lfu_node(l);
        }
        self.items[it] = None;
        self.free_items.push(it);
        self.num_of_keys -= 1;
    }

    /// Print the lfuList in the Lfu Cache.
    ///
    /// TBD: print the hashtable.
    pub fn print(&self, info: &str) {
        println!("\n\n\n--------  PrintLfuCache(): {} -----------\n", info);
        let mut l = self.lfu_head;
        while let Some(li) = l {
            let node = self.lfu(li);
            println!("\t ======  freq = {}, n = {} ====== \n", node.freq, node.n);
            let mut it = node.head;
            while let Some(ii) = it {
                let item = self.item(ii);
                println!("\t\t key = {}, value = {}", item.key, item.value);
                it = item.next;
            }
            l = node.next;
        }
    }

    fn find(&self, key: i64) -> Option<usize> {
        let b = self.bucket_index(key);
        self.buckets[b].iter().copied().find(|&i| self.item(i).key == key)
    }

    /// Put a pair of (key, value) into the hashtable.
    /// If `key` exists, both its value and access frequency are updated.
    ///
    /// If the cache is full, remove one ItemNode which has the least access frequency.
    /// If there is a tie, remove the tail node (least recently used) in the listWithSameFreq.
    ///
    /// Add new ItemNode and update the lfuList.
    pub fn put(&mut self, key: i64, value: i64) {
        if let Some(cur) = self.find(key) {
            self.item_mut(cur).value = value;
            self.update_lfu_list(cur);
            return;
        }

        if self.num_of_keys == self.capacity {
            // remove one node from the cache
            self.remove_one_key_from_cache();
        }

        // Same check as the C version: look at the last LfuNode in the lfuList
        let mut lfu_node = None;
        if self.num_of_keys > 0 {
            if let Some(last) = self.lfu_tail {
                if self.lfu(last).freq == 1 {
                    lfu_node = Some(last);
                }
            }
        }
        // If there is no LfuNode which has the frequency 1
        let l = match lfu_node {
            Some(l) => l,
            None => {
                let l = self.create_lfu_node(1);
                let head = self.lfu_head;
                self.insert_lfu_node(None, l, head);
                l
            }
        };
        self.add_new_item_node(key, value, l);
    }

    /// If found, update the access frequency and return Some(value); otherwise None.
    pub fn get(&mut self, key: i64) -> Option<i64> {
        let cur = self.find(key)?;
        self.update_lfu_list(cur);
        Some(self.item(cur).value)
    }
}
