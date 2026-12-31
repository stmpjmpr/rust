//! Channel groups result module.
//!
//! This module contains the results of the requests which manage channel groups,
//! and the bodies of the service responses from which they are made.

use crate::{
    core::{service_response::APIErrorBody, PubNubError},
    lib::{
        alloc::{string::String, vec::Vec},
        core::ops::Deref,
    },
};

/// The result of an add channels operation.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AddChannelsResult;

/// The result of a remove channels operation.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RemoveChannelsResult;

/// The result of a delete channel group operation.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeleteChannelGroupResult;

/// The result of a list channels operation.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ListChannelsResult {
    /// Names of the channels in the channel group.
    pub channels: Vec<String>,
}

impl Deref for ListChannelsResult {
    type Target = Vec<String>;

    fn deref(&self) -> &Self::Target {
        &self.channels
    }
}

/// Success response body of a request which changes a channel group.
///
/// # Example
/// ```json
/// {
///     "status": 200,
///     "message": "OK",
///     "service": "channel-registry",
///     "error": false
/// }
/// ```
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeChannelGroupSuccessBody {
    /// Whether the service reports an error. Always `false`.
    #[cfg_attr(feature = "serde", serde(deserialize_with = "deserialize_no_error"))]
    pub error: bool,
}

/// Success response body of a list channels request.
///
/// # Example
/// ```json
/// {
///     "status": 200,
///     "payload": {
///         "group": "family",
///         "channels": ["son", "daughter"]
///     },
///     "service": "channel-registry",
///     "error": false
/// }
/// ```
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListChannelsSuccessBody {
    /// Whether the service reports an error. Always `false`.
    #[cfg_attr(feature = "serde", serde(deserialize_with = "deserialize_no_error"))]
    pub error: bool,

    /// Content of the channel group.
    pub payload: ListChannelsPayload,
}

/// Content of a channel group.
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListChannelsPayload {
    /// Names of the channels in the channel group.
    pub channels: Vec<String>,
}

/// Deserialize the `error` field of a success response body.
///
/// An error response can have all the other fields of a success response, so
/// `true` is refused here and the response is read as an error instead.
#[cfg(feature = "serde")]
fn deserialize_no_error<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    if <bool as serde::Deserialize>::deserialize(deserializer)? {
        return Err(serde::de::Error::custom("error response"));
    }

    Ok(false)
}

/// Service response body for an add channels operation.
#[cfg_attr(feature = "serde", derive(serde::Deserialize), serde(untagged))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddChannelsResponseBody {
    /// The operation succeeded.
    SuccessResponse(ChangeChannelGroupSuccessBody),

    /// The operation failed. The body has the details of what went wrong.
    ErrorResponse(APIErrorBody),
}

impl TryFrom<AddChannelsResponseBody> for AddChannelsResult {
    type Error = PubNubError;

    fn try_from(value: AddChannelsResponseBody) -> Result<Self, Self::Error> {
        match value {
            AddChannelsResponseBody::SuccessResponse(_) => Ok(AddChannelsResult),
            AddChannelsResponseBody::ErrorResponse(response) => Err(response.into()),
        }
    }
}

/// Service response body for a remove channels operation.
#[cfg_attr(feature = "serde", derive(serde::Deserialize), serde(untagged))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoveChannelsResponseBody {
    /// The operation succeeded.
    SuccessResponse(ChangeChannelGroupSuccessBody),

    /// The operation failed. The body has the details of what went wrong.
    ErrorResponse(APIErrorBody),
}

impl TryFrom<RemoveChannelsResponseBody> for RemoveChannelsResult {
    type Error = PubNubError;

    fn try_from(value: RemoveChannelsResponseBody) -> Result<Self, Self::Error> {
        match value {
            RemoveChannelsResponseBody::SuccessResponse(_) => Ok(RemoveChannelsResult),
            RemoveChannelsResponseBody::ErrorResponse(response) => Err(response.into()),
        }
    }
}

/// Service response body for a delete channel group operation.
#[cfg_attr(feature = "serde", derive(serde::Deserialize), serde(untagged))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeleteChannelGroupResponseBody {
    /// The operation succeeded.
    SuccessResponse(ChangeChannelGroupSuccessBody),

    /// The operation failed. The body has the details of what went wrong.
    ErrorResponse(APIErrorBody),
}

impl TryFrom<DeleteChannelGroupResponseBody> for DeleteChannelGroupResult {
    type Error = PubNubError;

    fn try_from(value: DeleteChannelGroupResponseBody) -> Result<Self, Self::Error> {
        match value {
            DeleteChannelGroupResponseBody::SuccessResponse(_) => Ok(DeleteChannelGroupResult),
            DeleteChannelGroupResponseBody::ErrorResponse(response) => Err(response.into()),
        }
    }
}

/// Service response body for a list channels operation.
#[cfg_attr(feature = "serde", derive(serde::Deserialize), serde(untagged))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListChannelsResponseBody {
    /// The operation succeeded.
    SuccessResponse(ListChannelsSuccessBody),

    /// The operation failed. The body has the details of what went wrong.
    ErrorResponse(APIErrorBody),
}

impl TryFrom<ListChannelsResponseBody> for ListChannelsResult {
    type Error = PubNubError;

    fn try_from(value: ListChannelsResponseBody) -> Result<Self, Self::Error> {
        match value {
            ListChannelsResponseBody::SuccessResponse(response) => Ok(ListChannelsResult {
                channels: response.payload.channels,
            }),
            ListChannelsResponseBody::ErrorResponse(response) => Err(response.into()),
        }
    }
}
