use tokio::net::TcpStream;

pub struct Client {
    connection: TcpStream,
}

impl Client {
    pub async fn new(connection_address: String) -> Client {
        Client {
            connection: TcpStream::connect(connection_address)
                .await
                .expect("Cannot connect to tcp stream"),
        }
    }
}
