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
