use crate::messages::Msg;
use futures::SinkExt;
use prost::Message;
use tokio::{net::tcp::OwnedWriteHalf, sync::mpsc::Receiver, task::JoinHandle};
use tokio_util::codec::{FramedWrite, LengthDelimitedCodec};

///Spawns an asynchronous task that listens to any new messages sent by other online clients to this
///client and transmits those messages to them
///
///Does not panic on errors. Instead writes them to stderr
///
///# Arguments
/// * `writer` - A framed writer that wraps the write half of a TCP connection, using
///   length-delimited encoding to parse incoming byte frames. The writer is used for transmitting
///   the new messages onto the client
/// * `local_message_handler` - A channel receiver used to receive any new messages to the client
///
///# Returns
///Returns a join handle that can be used for awaiting on the task or cancel the task
pub async fn spawn_message_sender_task(
    mut writer: FramedWrite<OwnedWriteHalf, LengthDelimitedCodec>,
    mut local_message_receiver: Receiver<Msg>,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        while let Some(message) = local_message_receiver.recv().await {
            if let Err(error) = writer.send(message.encode_to_vec().into()).await {
                eprintln!("{:?}", error);
            }
        }
    })
}
