/********************************************************************************
            How to Use

    1.
        SimpleWebServer$ make

        SimpleWebServer$ ./main

    2.  Use nc as the client

        $ echo -e "GET / HTTP/1.1\r\nConnection: close\r\n\r\n" | nc localhost 8080

        HTTP/1.1 200 OK
        Server: Apache
        Connection: close
        Content-Type: text/html
        Content-Length: 134

        <html>
        <head>
        <meta http-equiv="refresh" content="1"></head>
        <body>
        <h1> Hello. Your ticket number is 00000015. </h1>
        </body>
        </html>

    3.  Open a browser as the client

        http://localhost:8080

                                                            COMP9024
 ***********************************************************************************/

mod stack;

use stack::Stack;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

const SERVER_PORT: u16 = 8080;
const BUFFER_SIZE: usize = 1024;

// ticket counter, protected by a mutex (mutual exclusion)
static COUNTER: Mutex<i64> = Mutex::new(0);

fn write_one_line(client: &mut TcpStream, msg: &str) {
    let _ = client.write_all(msg.as_bytes());
    let _ = client.write_all(b"\r\n");
}

fn do_error(msg: &str, err: std::io::Error) -> ! {
    // like perror()
    eprintln!("{}: {}", msg, err);
    std::process::exit(-1);
}

/*
    Chrome will send two HTTP requests:

    Favorite icon

        GET /favicon.ico HTTP/1.1

    Default URL

        GET / HTTP/1.1

    We only handle the default URL in this simple web server.
 */
fn run(mut client: TcpStream, stack: Arc<Mutex<Stack>>) {
    let default_request = b"GET / HTTP/1.1";
    let mut input_buf = [0u8; BUFFER_SIZE];

    let n = client.read(&mut input_buf).unwrap_or(0);
    let is_default_url = n >= default_request.len() && input_buf.starts_with(default_request);

    let mut ticket_num: i64 = 0;

    // 1. HTTP response line
    if is_default_url {
        write_one_line(&mut client, "HTTP/1.1 200 OK");
        let mut counter = COUNTER.lock().unwrap();
        *counter += 1;
        ticket_num = *counter;
    } else {
        write_one_line(&mut client, "HTTP/1.1 404 Not Found");
    }

    // 2. HTTP response headers
    write_one_line(&mut client, "Server: Apache");
    write_one_line(&mut client, "Connection: close");
    write_one_line(&mut client, "Content-Type: text/html");
    let response = if is_default_url {
        format!(
            "<html>\n\
             <head>\n\
             <meta http-equiv=\"refresh\" content=\"1\">\
             </head>\n\
             <body>\n\
             <h1> Hello. Your ticket number is {:08}. </h1>\n\
             </body>\n\
             </html>\n",
            ticket_num
        )
    } else {
        "<html>\n\
         <head>\n\
         </head>\n\
         <body>\n\
         <h1> 404 Not Found </h1>\n\
         </body>\n\
         </html>\n"
            .to_string()
    };
    write_one_line(&mut client, &format!("Content-Length: {}", response.len()));
    let _ = client.write_all(b"\r\n");

    // 3. HTTP response body
    write_one_line(&mut client, &response);
    // close the socket
    drop(client);

    // record that this thread has finished, so that the main thread can join it
    stack.lock().unwrap().push(thread::current().id());
}

fn main() {
    // Rust ignores SIGPIPE by default, like signal(SIGPIPE, SIG_IGN) in C.

    // a stack to store the thread IDs of the threads that have finished
    let stack = Arc::new(Mutex::new(Stack::new()));
    let mut workers: HashMap<thread::ThreadId, thread::JoinHandle<()>> = HashMap::new();

    // socket() + setsockopt(SO_REUSEADDR) + bind() + listen():
    // on Unix, std's TcpListener::bind sets SO_REUSEADDR and listens with a default backlog.
    let listener = match TcpListener::bind(("0.0.0.0", SERVER_PORT)) {
        Ok(l) => l,
        Err(e) => do_error("bind() failed", e),
    };

    loop {
        let client = match listener.accept() {
            Ok((s, _addr)) => s,
            Err(e) => {
                eprintln!("accept() failed: {}", e);
                continue;
            }
        };
        // Handle the HTTP request in a worker thread
        let st = Arc::clone(&stack);
        let handle = match thread::Builder::new().spawn(move || run(client, st)) {
            Ok(h) => h,
            Err(e) => do_error("pthread_create() failed", e),
        };
        workers.insert(handle.thread().id(), handle);

        // join the threads that have finished (like pthread_join() in C)
        let mut s = stack.lock().unwrap();
        while !s.is_empty() {
            let tid = s.pop();
            if let Some(h) = workers.remove(&tid) {
                let _ = h.join();
            }
        }
    }
}
