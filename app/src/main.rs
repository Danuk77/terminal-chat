use futures::{SinkExt};
use prost::Message;
use tokio::{net::TcpStream};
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
    let new_message = Msg {
        content: "Example message".to_string(),
        sender_id: 1,
        receiver_id: 2,
    };

    send_message(stream, new_message).await;
}

async fn send_message(stream: TcpStream, message: Msg) {
    let mut writer = FramedWrite::new(stream, LengthDelimitedCodec::new());
    writer
        .send(message.encode_to_vec().into())
        .await
        .expect("Failed to send the message");
}
