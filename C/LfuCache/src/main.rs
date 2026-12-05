mod lfu_cache;

use lfu_cache::LfuCache;

fn main() {
    let n: i64 = 4;
    // put()
    let mut cache = LfuCache::new(n);
    for i in 1..=n {
        cache.put(i, i * 10);
        let info = format!("put({}, {})", i, i * 10);
        cache.print(&info);
    }
    // get()
    for _repeat in 1..2 {
        for i in 1..=n {
            let found = cache.get(i);
            let info = format!("get({})", i);
            cache.print(&info);
            if let Some(value) = found {
                println!("<{}, {}>", i, value);
            }
        }
    }
    // put new keys
    for i in n + 1..=2 * n {
        cache.put(i, i * 10);
        let info = format!("put({}, {})", i, i * 10);
        cache.print(&info);
    }
}
