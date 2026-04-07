use std::{
    io::{BufReader, prelude::*},
    net::{TcpListener, TcpStream},
    thread,
    time::Duration,
};

fn main() -> std::io::Result<()> {
    // Bind a TcpListener to "127.0.0.1:7878".
    let listener = TcpListener::bind("127.0.0.1:7878")?;
    // listener.set_nonblocking(true)?; - causes: Error: Os { code: 35, kind: WouldBlock, message: "Resource temporarily unavailable" }
    println!("Server running on 127.0.0.1:7878...");

    // Iterate over incoming connections
    for stream in listener.incoming() {
        let stream = stream?;

        println!("Connection established! Handing over to logic...");
        handle_connection(stream);
    }

    Ok(())
}

fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let _ = buf_reader
        .lines()
        .map(|result| result.unwrap())
        .take_while(|line| !line.is_empty())
        .collect::<Vec<_>>();

    println!("Request received. Simulating 5-second slow DB query...");

    // Freeze the thread for 5 seconds BEFORE responding
    thread::sleep(Duration::from_secs(5));

    let response = "HTTP/1.1 200 OK\r\n\r\nHello from the slow server!";
    stream.write_all(response.as_bytes()).unwrap();

    println!("Response sent.\n");
}
