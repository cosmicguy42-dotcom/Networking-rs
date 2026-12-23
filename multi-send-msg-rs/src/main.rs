use std::thread;
use std::error::Error;
use axum::{extract::State, routing::get, Router};
use tokio::io::AsyncWriteExt;
use std::{
    io::prelude::*,
    net::{TcpListener, TcpStream},
};


const ADDR: &str = "0.0.0.0:8080";  




async fn handle_msg(State(msg): State<String>) -> String {
    format!("The variable passed was: {}", msg)
}


fn handle_client(mut stream: TcpStream) -> Option<String> {
    let mut buffer = [0u8; 1024];

        match stream.read(&mut buffer) {
            Ok(0) => {  
                return None; 
            }

            Ok(bytes_read) => {

                let msg = String::from_utf8_lossy(&buffer[..bytes_read]);
                println!("Recepted {:?}", msg);


                if let Err(e) = stream.write_all(msg.as_bytes()) {
                    eprintln!("Error: {e}");   
                    return None; 
                } 
                Some(msg.into_owned())
            }
            Err(e) => 
            {
                eprint!("Error: \n{}", e);
                return None; 
            }
    }
}



fn main() -> std::io::Result<()> 
{

    let listener = TcpListener::bind(ADDR)?;

    println!("Waiting to get a message at {ADDR}");
    for stream in listener.incoming()
    {
        match stream {
            Ok(stream) => {

                thread::spawn(move || {
                    handle_client(stream);
                });
                    
            }
            Err(e) => eprintln!("Error while intercepting the steam: {}", e),
        }
    }
    Ok(())
}
