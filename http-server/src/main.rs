use std::{
    fs,
    io::{BufReader, prelude::*},
    net::{TcpListener, TcpStream},
};

fn handle_connection(mut stream: TcpStream) 
{

    let buf_reader = BufReader::new(&stream);
    
    let http_request: Vec<_> = buf_reader
        .lines()
        .map(|result| result.unwrap())
        .take_while(|line| !line.is_empty())
        .collect();

    println!("Request: {http_request:#?}");

    let status_line = "HTTP/1.1 200 OK";

    let contents = fs::read_to_string("main.html").unwrap();
    let length = contents.len();
    
    let respond = format!(
        "{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}"
    );

    stream.write_all(respond.as_bytes()).unwrap();
}

fn main() {
    let ip = "127.0.0.1:7878";

    println!("Server at: {ip}");
    let listener = TcpListener::bind(ip).unwrap();

    for stream in listener.incoming() {
        let stream = stream.unwrap();

        handle_connection(stream);
    }
}

