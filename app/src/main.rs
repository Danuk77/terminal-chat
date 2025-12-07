use std::{
    net::{TcpStream},
    io::Write
};

fn main() {
    let mut connection = TcpStream::connect("127.0.0.1:3456").expect("Cannot connect to the server.");
    connection.write_all(b"Hello from app\n").expect("Cannot write buffer to tcp connection");
}
