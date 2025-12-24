use crate::messages::Msg;
use futures::StreamExt;
use prost::Message;
use tokio::{net::tcp::OwnedReadHalf, sync::mpsc::Sender, task::JoinHandle};
use tokio_util::codec::{FramedRead, LengthDelimitedCodec};

///Spawns an asynchronous task that decodes and transmits all received messages to a framed reader to the
///global message handler.
///
///Does not panic on errors. Instead writes them to stderr
///
///# Arguments
/// * `reader` - A framed reader that wraps the read half of a TCP connection, using
///   length-delimited encoding to parse incoming byte frames.
/// * `global_message_transmission_channel` - A channel sender used to forward successfully
///   decoded messages to the global message handler.
///
///# Returns
///Returns a join handle that can be used for awaiting on the task or cancel the task
pub async fn spawn_message_receiver_task(
    mut reader: FramedRead<OwnedReadHalf, LengthDelimitedCodec>,
    global_message_transmission_channel: Sender<Msg>,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        while let Some(Ok(encoded_message)) = reader.next().await {
            match Msg::decode(encoded_message) {
                Ok(new_message) => {
                    // TODO: Do we need to acknowledge the frontend that the message was received?
                    if let Err(error) = global_message_transmission_channel.send(new_message).await
                    {
                        eprintln!("{:?}", error);
                    }
                }
                Err(error) => {
                    eprintln!("{:?}", error);
                }
            }
        }
    })
}
