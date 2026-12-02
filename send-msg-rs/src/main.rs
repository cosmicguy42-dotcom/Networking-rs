use axum::{extract::State, routing::get, Router};
use std::{
    io::prelude::*,
    net::{TcpListener, TcpStream},
};


async fn handle_msg(State(msg): State<String>) -> String {
    format!("The variable passed was: {}", msg)
}

fn handle_conexion(mut stream: TcpStream) -> Option<String> {
    let mut buffer = [0u8; 1024];

       match stream.read(&mut buffer) {
        Ok(bytes_read) => {
            if bytes_read == 0 {
                return None;
            }

            let msg = String::from_utf8_lossy(&buffer[..bytes_read]).into_owned();
            println!("Recepted {:?}", msg);
            Some(msg)
        }
        Err(e) => 
        {
            eprint!("Error: \n{}", e);
            None 
        }
    }
 
}



fn main() -> std::io::Result<()> 
{
    let ip = "127.0.0.1:8080";

    let listener = TcpListener::bind(ip)?;

    println!("Waiting to get a message at {ip}");
    for stream in listener.incoming()
    {
        match stream {
            Ok(stream) => {
                if let Some(msg) = handle_conexion(stream) {
                    let router: Router<()> = Router::new()
                        .route("/", get(handle_msg))
                        .with_state(msg); 

                } else {
                    eprintln!("Client disconnected or sent empty data.");
                }
                    
            }
            Err(e) => eprintln!("Error while intercepting the steam: {}", e),
        }
    }
    Ok(())
}
