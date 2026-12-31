//! # Channel groups builders module.
//!
//! Module contains the builders of the requests which manage channel groups.

#[doc(inline)]
pub use add_channels::{AddChannelsRequest, AddChannelsRequestBuilder};
pub mod add_channels;

#[doc(inline)]
pub use remove_channels::{RemoveChannelsRequest, RemoveChannelsRequestBuilder};
pub mod remove_channels;

#[doc(inline)]
pub use list_channels::{ListChannelsRequest, ListChannelsRequestBuilder};
pub mod list_channels;

#[doc(inline)]
pub use delete_channel_group::{DeleteChannelGroupRequest, DeleteChannelGroupRequestBuilder};
pub mod delete_channel_group;

use crate::{
    core::{
        utils::{
            encoding::{url_encode_extended, UrlEncodeExtension},
            headers::{APPLICATION_JSON, CONTENT_TYPE},
        },
        TransportMethod, TransportRequest,
    },
    dx::pubnub_client::PubNubClientInstance,
    lib::{
        alloc::{
            format,
            string::{String, ToString},
        },
        collections::HashMap,
    },
};

/// Validate the parts which every channel group request needs: the
/// `subscribe_key` of the client and the name of the group.
fn validate_channel_group<T, D>(
    client: &Option<PubNubClientInstance<T, D>>,
    channel_group: &Option<String>,
) -> Result<(), String> {
    if let Some(client) = client {
        if client.config.subscribe_key.is_empty() {
            return Err("Incomplete PubNub client configuration: 'subscribe_key' is empty.".into());
        }
    }

    if channel_group.as_deref().unwrap_or_default().is_empty() {
        return Err("Channel group name should not be empty".into());
    }

    Ok(())
}

/// Validate the list of channels to add or remove.
fn validate_channels(channels: Option<&[String]>) -> Result<(), String> {
    let channels = channels.unwrap_or_default();

    if channels.is_empty() {
        return Err("At least one channel should be provided".into());
    }

    if channels.iter().any(|channel| channel.is_empty()) {
        return Err("Channel names should not be empty".into());
    }

    Ok(())
}

/// Create a transport request for the channel group.
///
/// `action` is the part of the path which follows the name of the group.
fn transport_request<T, D>(
    client: &PubNubClientInstance<T, D>,
    channel_group: &str,
    action: &str,
    query_parameters: HashMap<String, String>,
) -> TransportRequest {
    let config = &client.config;

    TransportRequest {
        path: format!(
            "/v1/channel-registration/sub-key/{}/channel-group/{}{action}",
            config.subscribe_key,
            url_encode_extended(channel_group.as_bytes(), UrlEncodeExtension::NonChannelPath)
        ),
        query_parameters,
        method: TransportMethod::Get,
        headers: [(CONTENT_TYPE.to_string(), APPLICATION_JSON.to_string())].into(),
        body: None,
        #[cfg(feature = "std")]
        timeout: config.transport.request_timeout,
    }
}
