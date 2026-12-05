mod queue;

use queue::{Queue, QueueItem};

const NUM_OF_ITERATIONS: i64 = 3;

/// Create the sub-directory 'images' (if not present) and remove the *.dot and *.png files in it.
fn prepare_images_dir() {
    let _ = std::fs::create_dir_all("images");
    if let Ok(entries) = std::fs::read_dir("images") {
        for e in entries.flatten() {
            let p = e.path();
            if matches!(p.extension().and_then(|s| s.to_str()), Some("dot") | Some("png")) {
                let _ = std::fs::remove_file(p);
            }
        }
    }
}

fn main() {
    let len = 7;
    let mut queue = Queue::new();
    let mut iteration_cnt = 0;
    let mut img_count = 0;

    // create a sub-directory 'images' (if it is not present) in the current directory
    // remove the *.dot and *.png files in the directory 'images'
    prepare_images_dir();

    queue.gen_one_image("CircularQueue", "images/CircularQueue", img_count);
    img_count += 1;

    while iteration_cnt < NUM_OF_ITERATIONS {
        print!("\n\n******************** count == {} *********************\n\n", iteration_cnt);
        for i in 1..=len {
            let item: QueueItem = i * 10;
            println!("\nQueueEnqueue(pQueue, {})", item);
            queue.enqueue(item);
            queue.print();
            queue.gen_one_image("CircularQueue", "images/CircularQueue", img_count);
            img_count += 1;
        }
        print!("\nQueuePeek(pQueue): {}\n\n", queue.peek());
        queue.print();

        while !queue.is_empty() {
            let item = queue.dequeue();
            println!("\nQueueDequeue(pQueue) returns {}", item);
            queue.print();
            queue.gen_one_image("CircularQueue", "images/CircularQueue", img_count);
            img_count += 1;
        }
        iteration_cnt += 1;
    }
}
