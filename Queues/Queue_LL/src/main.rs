mod queue;

use queue::Queue;

fn main() {
    let arr = [30, 20, 50, 60, 70];
    let mut queue = Queue::new();

    for &x in arr.iter() {
        println!("\nQueueEnqueue(pQueue, {})", x);
        queue.enqueue(x);
        queue.print();
    }
    print!("\nQueuePeek(pQueue): {}\n\n", queue.peek());
    queue.print();

    while !queue.is_empty() {
        let item = queue.dequeue();
        println!("\nQueueDequeue(pQueue) returns {}", item);
        queue.print();
    }
}
