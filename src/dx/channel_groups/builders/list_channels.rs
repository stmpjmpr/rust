//! # List channels request module.
//!
//! This module contains the [`ListChannelsRequestBuilder`], which lets you make
//! and execute a request that lists the channels of a channel group.

use derive_builder::Builder;

use crate::{
    core::{Deserializer, PubNubError, Transport, TransportRequest},
    dx::{
        channel_groups::{builders, ListChannelsResponseBody, ListChannelsResult},
        pubnub_client::PubNubClientInstance,
    },
    lib::{
        alloc::string::{String, ToString},
        collections::HashMap,
    },
};

/// The [`ListChannelsRequestBuilder`] is used to build a request that lists the
/// channels of a channel group.
///
/// This struct is used by the [`list_channels_in_channel_group`] method of the
/// [`PubNubClient`].
///
/// [`list_channels_in_channel_group`]: crate::dx::PubNubClient::list_channels_in_channel_group
/// [`PubNubClient`]: crate::PubNubClient
#[derive(Builder, Debug)]
#[builder(
    pattern = "owned",
    build_fn(vis = "pub(in crate::dx::channel_groups)", validate = "Self::validate"),
    no_std
)]
pub struct ListChannelsRequest<T, D> {
    /// Current client which can provide transportation to perform the request.
    ///
    /// This field is used to get [`Transport`] to perform the request.
    #[builder(field(vis = "pub(in crate::dx::channel_groups)"), setter(custom))]
    pub(in crate::dx::channel_groups) pubnub_client: PubNubClientInstance<T, D>,

    /// Name of the channel group.
    #[builder(field(vis = "pub(in crate::dx::channel_groups)"), setter(custom))]
    pub(in crate::dx::channel_groups) channel_group: String,
}

impl<T, D> ListChannelsRequestBuilder<T, D> {
    /// Validate user-provided data for request builder.
    ///
    /// Validator ensure that list of provided data is enough to build valid
    /// request instance.
    fn validate(&self) -> Result<(), String> {
        builders::validate_channel_group(&self.pubnub_client, &self.channel_group)
    }

    /// Build [`ListChannelsRequest`] from builder.
    fn request(self) -> Result<ListChannelsRequest<T, D>, PubNubError> {
        self.build()
            .map_err(|err| PubNubError::general_api_error(err.to_string(), None, None))
    }
}

impl<T, D> ListChannelsRequest<T, D> {
    /// Create transport request from the request builder.
    fn transport_request(&self) -> TransportRequest {
        builders::transport_request(&self.pubnub_client, &self.channel_group, "", HashMap::new())
    }
}

impl<T, D> ListChannelsRequestBuilder<T, D>
where
    T: Transport + 'static,
    D: Deserializer + 'static,
{
    /// Build and call asynchronous request.
    pub async fn execute(self) -> Result<ListChannelsResult, PubNubError> {
        let request = self.request()?;
        let transport_request = request.transport_request();
        let client = request.pubnub_client.clone();
        let deserializer = client.deserializer.clone();

        transport_request
            .send::<ListChannelsResponseBody, _, _, _>(
                &client.transport,
                deserializer,
                #[cfg(feature = "std")]
                &client.config.transport.retry_configuration,
                #[cfg(feature = "std")]
                &client.runtime,
            )
            .await
    }
}

#[cfg(feature = "blocking")]
impl<T, D> ListChannelsRequestBuilder<T, D>
where
    T: crate::core::blocking::Transport,
    D: Deserializer + 'static,
{
    /// Build and call synchronous request.
    pub fn execute_blocking(self) -> Result<ListChannelsResult, PubNubError> {
        let request = self.request()?;
        let transport_request = request.transport_request();
        let client = request.pubnub_client.clone();
        let deserializer = client.deserializer.clone();

        transport_request
            .send_blocking::<ListChannelsResponseBody, _, _, _>(&client.transport, deserializer)
    }
}
