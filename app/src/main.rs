use futures::SinkExt;
use prost::Message;
use std::io::{self, BufRead};
use std::thread;
use tokio::net::TcpStream;
use tokio::sync::mpsc::{self, Receiver};
use tokio_util::codec::{FramedWrite, LengthDelimitedCodec};

pub mod schemas {
    include!(concat!(env!("OUT_DIR"), "/schemas.rs"));
}

use schemas::Msg;

#[tokio::main]
async fn main() {
    let stream = TcpStream::connect("0.0.0.0:3456")
        .await
        .expect("Cannot connect to tcp stream");
    let (sender, receiver) = mpsc::channel::<String>(16);
    let io_thread = thread::spawn(move || {
        read_user_input(sender);
    });
    process_user_input(stream, receiver).await;
    io_thread.join().expect("Cannot safely stop io thread");
}

fn read_user_input(sender: mpsc::Sender<String>) {
    let stdin = io::stdin();
    let handle = stdin.lock();
    for line in handle.lines(){
        let line = line.expect("Encountered error whilst reading user input");
        sender.blocking_send(line.trim().to_string()).unwrap();
    }
}

async fn process_user_input(stream: TcpStream, mut receiver: Receiver<String>) {
    let mut writer = FramedWrite::new(stream, LengthDelimitedCodec::new());
    while let Some(message) = receiver.recv().await {
        let message_to_transmit = Msg {
            sender_id: 1,
            receiver_id: 2,
            content: message,
        };
        writer
            .send(message_to_transmit.encode_to_vec().into())
            .await
            .expect("Failed to send the message");
    }
}
