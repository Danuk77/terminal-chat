use futures::StreamExt;
use prost::Message;
use tokio::net::{TcpListener, TcpStream};
use tokio_util::codec::{FramedRead, LengthDelimitedCodec};

pub mod schemas {
    include!(concat!(env!("OUT_DIR"), "/schemas.rs"));
}

use schemas::Msg;

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("0.0.0.0:3456").await.expect(
        "The specified port number is already used. Please specify a different port number",
    );

    loop {
        let (stream, _) = listener
            .accept()
            .await
            .expect("Cannot receive any messages from the port.");

        tokio::spawn(async move {
            println!("New connection created");
            handle_connection(stream).await;
        });
    }
}

async fn handle_connection(stream: TcpStream) {
    let mut reader = FramedRead::new(stream, LengthDelimitedCodec::new());
    while let Some(Ok(encoded_message)) = reader.next().await {
        let message = Msg::decode(encoded_message);
        match message {
            Ok(message) => println!("{:#?}", message.content),
            Err(error) => eprintln!("{:#?}", error),
        }
    }
}
