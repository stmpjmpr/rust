//! # Remove channels request module.
//!
//! This module contains the [`RemoveChannelsRequestBuilder`], which lets you
//! make and execute a request that removes channels from a channel group.

use derive_builder::Builder;

use crate::{
    core::{Deserializer, PubNubError, Transport, TransportRequest},
    dx::{
        channel_groups::{builders, RemoveChannelsResponseBody, RemoveChannelsResult},
        pubnub_client::PubNubClientInstance,
    },
    lib::alloc::{
        string::{String, ToString},
        vec::Vec,
    },
};

/// The [`RemoveChannelsRequestBuilder`] is used to build a request that removes
/// channels from a channel group.
///
/// This struct is used by the [`remove_channels_from_channel_group`] method of the
/// [`PubNubClient`].
///
/// [`remove_channels_from_channel_group`]: crate::dx::PubNubClient::remove_channels_from_channel_group
/// [`PubNubClient`]: crate::PubNubClient
#[derive(Builder, Debug)]
#[builder(
    pattern = "owned",
    build_fn(vis = "pub(in crate::dx::channel_groups)", validate = "Self::validate"),
    no_std
)]
pub struct RemoveChannelsRequest<T, D> {
    /// Current client which can provide transportation to perform the request.
    ///
    /// This field is used to get [`Transport`] to perform the request.
    #[builder(field(vis = "pub(in crate::dx::channel_groups)"), setter(custom))]
    pub(in crate::dx::channel_groups) pubnub_client: PubNubClientInstance<T, D>,

    /// Name of the channel group.
    #[builder(field(vis = "pub(in crate::dx::channel_groups)"), setter(custom))]
    pub(in crate::dx::channel_groups) channel_group: String,

    /// Names of the channels to remove.
    #[builder(field(vis = "pub(in crate::dx::channel_groups)"), setter(custom))]
    pub(in crate::dx::channel_groups) channels: Vec<String>,
}

impl<T, D> RemoveChannelsRequestBuilder<T, D> {
    /// Names of the channels to remove.
    ///
    /// A comma separates the names in the request, so a name which contains one
    /// counts as two channels.
    pub fn channels<I>(mut self, channels: I) -> Self
    where
        I: IntoIterator,
        I::Item: AsRef<str>,
    {
        self.channels = Some(
            channels
                .into_iter()
                .map(|channel| channel.as_ref().to_string())
                .collect(),
        );

        self
    }

    /// Validate user-provided data for request builder.
    ///
    /// Validator ensure that list of provided data is enough to build valid
    /// request instance.
    fn validate(&self) -> Result<(), String> {
        builders::validate_channel_group(&self.pubnub_client, &self.channel_group)
            .and_then(|_| builders::validate_channels(self.channels.as_deref()))
    }

    /// Build [`RemoveChannelsRequest`] from builder.
    fn request(self) -> Result<RemoveChannelsRequest<T, D>, PubNubError> {
        self.build()
            .map_err(|err| PubNubError::general_api_error(err.to_string(), None, None))
    }
}

impl<T, D> RemoveChannelsRequest<T, D> {
    /// Create transport request from the request builder.
    fn transport_request(&self) -> TransportRequest {
        builders::transport_request(
            &self.pubnub_client,
            &self.channel_group,
            "",
            [("remove".into(), self.channels.join(","))].into(),
        )
    }
}

impl<T, D> RemoveChannelsRequestBuilder<T, D>
where
    T: Transport + 'static,
    D: Deserializer + 'static,
{
    /// Build and call asynchronous request.
    pub async fn execute(self) -> Result<RemoveChannelsResult, PubNubError> {
        let request = self.request()?;
        let transport_request = request.transport_request();
        let client = request.pubnub_client.clone();
        let deserializer = client.deserializer.clone();

        transport_request
            .send::<RemoveChannelsResponseBody, _, _, _>(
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
impl<T, D> RemoveChannelsRequestBuilder<T, D>
where
    T: crate::core::blocking::Transport,
    D: Deserializer + 'static,
{
    /// Build and call synchronous request.
    pub fn execute_blocking(self) -> Result<RemoveChannelsResult, PubNubError> {
        let request = self.request()?;
        let transport_request = request.transport_request();
        let client = request.pubnub_client.clone();
        let deserializer = client.deserializer.clone();

        transport_request
            .send_blocking::<RemoveChannelsResponseBody, _, _, _>(&client.transport, deserializer)
    }
}
