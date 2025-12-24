use anyhow::{Context, Result};
use futures::{SinkExt, StreamExt};
use prost::Message;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio_util::codec::{FramedRead, FramedWrite, LengthDelimitedCodec};

use crate::{
    auth::{AccessToken, AuthenticationStatus},
    authentication::keycloak::introspect_token,
    user_details::Identity,
};

/// Authenticates a client using an access token sent over the connection.
///
/// The function:
/// * Reads the next length-delimited frame from `reader`, expecting an encoded access token.
/// * Decodes the received bytes into an [`AccessToken`].
/// * Introspects the token with the authentication server.
/// * Sends an [`AuthenticationStatus`] response back to the client indicating success or failure.
///
/// On successful authentication, an [`Identity`] containing the user ID and username
/// extracted from the token claims is returned.
///
/// # Arguments
/// * `reader` – Framed reader for receiving the client’s access token.
/// * `writer` – Framed writer for sending authentication status back to the client.
///
/// # Returns
/// * `Ok(Identity)` if the token is valid and authentication succeeds.
/// * `Err(_)` if the connection closes, the token cannot be decoded, introspection fails,
///   or sending the authentication status fails.
///
/// # Protocol
/// The client must send exactly one length-delimited frame containing the encoded access token.
/// The server responds with a single [`AuthenticationStatus`] frame.
///
/// # Errors
/// Errors are propagated using [`anyhow::Result`] and include:
/// - Connection closed before a token is received
/// - Invalid or undecodable access token
/// - Token introspection failure
/// - I/O errors while sending the authentication response
pub async fn authenticate_client(
    reader: &mut FramedRead<OwnedReadHalf, LengthDelimitedCodec>,
    writer: &mut FramedWrite<OwnedWriteHalf, LengthDelimitedCodec>,
) -> Result<Identity> {
    let access_token = reader
        .next()
        .await
        .context("Connection closed")?
        .context("Did not receive access token")?;

    let token = AccessToken::decode(access_token).context("Could not decode access token")?;

    match introspect_token(token.token).await {
        Ok(token_claims) => {
            writer
                .send(AuthenticationStatus { status: true }.encode_to_vec().into())
                .await?;
            Ok(Identity {
                user_id: token_claims.sub,
                user_name: token_claims.preferred_username,
            })
        }
        Err(error) => {
            writer
                .send(
                    AuthenticationStatus { status: false }
                        .encode_to_vec()
                        .into(),
                )
                .await?;
            Err(error)
        }
    }
}
