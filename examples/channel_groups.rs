use pubnub::{Keyset, PubNubClientBuilder};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn snafu::Error>> {
    let publish_key = env::var("SDK_PUB_KEY")?;
    let subscribe_key = env::var("SDK_SUB_KEY")?;

    let client = PubNubClientBuilder::with_reqwest_transport()
        .with_keyset(Keyset {
            subscribe_key,
            publish_key: Some(publish_key),
            secret_key: None,
        })
        .with_user_id("user_id")
        .build()?;

    println!("running!");

    client
        .add_channels_to_channel_group("family")
        .channels(["son", "daughter"])
        .execute()
        .await?;

    client
        .remove_channels_from_channel_group("family")
        .channels(["son"])
        .execute()
        .await?;

    let result = client
        .list_channels_in_channel_group("family")
        .execute()
        .await?;

    println!("Channels: {:?}", result.channels);

    client.delete_channel_group("family").execute().await?;

    println!("Channel group deleted");

    Ok(())
}
