//! # Channel groups module.
//!
//! A channel group is a named set of channels to which a client can subscribe
//! with a single name. This module contains request builders which let you
//! manage the channels of a group: [`AddChannelsRequestBuilder`],
//! [`RemoveChannelsRequestBuilder`], [`ListChannelsRequestBuilder`] and
//! [`DeleteChannelGroupRequestBuilder`].

#[doc(inline)]
pub use builders::*;
pub mod builders;

#[doc(inline)]
pub use result::{
    AddChannelsResponseBody, AddChannelsResult, DeleteChannelGroupResponseBody,
    DeleteChannelGroupResult, ListChannelsResponseBody, ListChannelsResult,
    RemoveChannelsResponseBody, RemoveChannelsResult,
};
pub mod result;

use crate::{dx::pubnub_client::PubNubClientInstance, lib::alloc::string::String};

impl<T, D> PubNubClientInstance<T, D> {
    /// Create a request builder to add channels to a channel group.
    ///
    /// A group which doesn't exist yet is created. One call adds up to **200**
    /// channels. The client doesn't split or refuse a longer list: the service
    /// decides what to do with it.
    ///
    /// Instance of [`AddChannelsRequestBuilder`] returned.
    ///
    /// # Example
    /// ```rust,no_run
    /// # use pubnub::{Keyset, PubNubClientBuilder};
    /// #
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let pubnub = // PubNubClient
    /// #     PubNubClientBuilder::with_reqwest_transport()
    /// #         .with_keyset(Keyset {
    /// #             subscribe_key: "demo",
    /// #             publish_key: None,
    /// #             secret_key: None
    /// #         })
    /// #         .with_user_id("uuid")
    /// #         .build()?;
    /// pubnub
    ///     .add_channels_to_channel_group("family")
    ///     .channels(["son", "daughter"])
    ///     .execute()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn add_channels_to_channel_group<N>(
        &self,
        channel_group: N,
    ) -> AddChannelsRequestBuilder<T, D>
    where
        N: Into<String>,
    {
        AddChannelsRequestBuilder {
            pubnub_client: Some(self.clone()),
            channel_group: Some(channel_group.into()),
            ..Default::default()
        }
    }

    /// Create a request builder to remove channels from a channel group.
    ///
    /// Instance of [`RemoveChannelsRequestBuilder`] returned.
    ///
    /// # Example
    /// ```rust,no_run
    /// # use pubnub::{Keyset, PubNubClientBuilder};
    /// #
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let pubnub = // PubNubClient
    /// #     PubNubClientBuilder::with_reqwest_transport()
    /// #         .with_keyset(Keyset {
    /// #             subscribe_key: "demo",
    /// #             publish_key: None,
    /// #             secret_key: None
    /// #         })
    /// #         .with_user_id("uuid")
    /// #         .build()?;
    /// pubnub
    ///     .remove_channels_from_channel_group("family")
    ///     .channels(["son"])
    ///     .execute()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn remove_channels_from_channel_group<N>(
        &self,
        channel_group: N,
    ) -> RemoveChannelsRequestBuilder<T, D>
    where
        N: Into<String>,
    {
        RemoveChannelsRequestBuilder {
            pubnub_client: Some(self.clone()),
            channel_group: Some(channel_group.into()),
            ..Default::default()
        }
    }

    /// Create a request builder to list the channels of a channel group.
    ///
    /// Instance of [`ListChannelsRequestBuilder`] returned.
    ///
    /// # Example
    /// ```rust,no_run
    /// # use pubnub::{Keyset, PubNubClientBuilder};
    /// #
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let pubnub = // PubNubClient
    /// #     PubNubClientBuilder::with_reqwest_transport()
    /// #         .with_keyset(Keyset {
    /// #             subscribe_key: "demo",
    /// #             publish_key: None,
    /// #             secret_key: None
    /// #         })
    /// #         .with_user_id("uuid")
    /// #         .build()?;
    /// let result = pubnub
    ///     .list_channels_in_channel_group("family")
    ///     .execute()
    ///     .await?;
    ///
    /// println!("Channels: {:?}", result.channels);
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_channels_in_channel_group<N>(
        &self,
        channel_group: N,
    ) -> ListChannelsRequestBuilder<T, D>
    where
        N: Into<String>,
    {
        ListChannelsRequestBuilder {
            pubnub_client: Some(self.clone()),
            channel_group: Some(channel_group.into()),
        }
    }

    /// Create a request builder to delete a channel group.
    ///
    /// Instance of [`DeleteChannelGroupRequestBuilder`] returned.
    ///
    /// # Example
    /// ```rust,no_run
    /// # use pubnub::{Keyset, PubNubClientBuilder};
    /// #
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let pubnub = // PubNubClient
    /// #     PubNubClientBuilder::with_reqwest_transport()
    /// #         .with_keyset(Keyset {
    /// #             subscribe_key: "demo",
    /// #             publish_key: None,
    /// #             secret_key: None
    /// #         })
    /// #         .with_user_id("uuid")
    /// #         .build()?;
    /// pubnub.delete_channel_group("family").execute().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_channel_group<N>(
        &self,
        channel_group: N,
    ) -> DeleteChannelGroupRequestBuilder<T, D>
    where
        N: Into<String>,
    {
        DeleteChannelGroupRequestBuilder {
            pubnub_client: Some(self.clone()),
            channel_group: Some(channel_group.into()),
        }
    }
}

#[cfg(test)]
mod it_should {
    use super::*;
    use crate::{
        core::{
            blocking, PubNubError, Transport, TransportMethod, TransportRequest, TransportResponse,
        },
        lib::alloc::{sync::Arc, vec, vec::Vec},
        providers::deserialization_serde::DeserializerSerde,
        transport::middleware::PubNubMiddleware,
        Keyset, PubNubClientBuilder,
    };
    use spin::Mutex;
    use test_case::test_case;

    const PATH: &str = "/v1/channel-registration/sub-key/demo/channel-group/family";

    const SUCCESS: &str =
        r#"{"status":200,"message":"OK","service":"channel-registry","error":false}"#;

    const LIST: &str = r#"{"status":200,"payload":{"channels":["son","daughter"],"group":"family"},"service":"channel-registry","error":false}"#;

    /// Has every field which the success bodies read, so only `error` tells them
    /// apart.
    const FORBIDDEN: &str = r#"{"status":403,"message":"Forbidden","payload":{"channels":["son"],"channel-groups":["family"]},"service":"Access Manager","error":true}"#;

    type Client = PubNubClientInstance<PubNubMiddleware<MockTransport>, DeserializerSerde>;

    /// Transport which records requests and always gives the same response.
    #[derive(Clone)]
    struct MockTransport {
        status: u16,
        body: &'static str,
        requests: Arc<Mutex<Vec<TransportRequest>>>,
    }

    impl MockTransport {
        fn new(status: u16, body: &'static str) -> Self {
            Self {
                status,
                body,
                requests: Default::default(),
            }
        }

        fn response(&self, request: TransportRequest) -> TransportResponse {
            assert_eq!(request.method, TransportMethod::Get);
            #[cfg(feature = "std")]
            assert_eq!(request.timeout, 10);

            self.requests.lock().push(request);

            TransportResponse {
                status: self.status,
                body: Some(self.body.into()),
                ..Default::default()
            }
        }

        /// Path and value of the `add` and `remove` query parameters of each
        /// request.
        fn sent(&self) -> Vec<(String, Option<String>, Option<String>)> {
            self.requests
                .lock()
                .iter()
                .map(|request| {
                    (
                        request.path.clone(),
                        request.query_parameters.get("add").cloned(),
                        request.query_parameters.get("remove").cloned(),
                    )
                })
                .collect()
        }
    }

    #[async_trait::async_trait]
    impl Transport for MockTransport {
        async fn send(&self, request: TransportRequest) -> Result<TransportResponse, PubNubError> {
            Ok(self.response(request))
        }
    }

    impl blocking::Transport for MockTransport {
        fn send(&self, request: TransportRequest) -> Result<TransportResponse, PubNubError> {
            Ok(self.response(request))
        }
    }

    fn keyset(secret_key: Option<&str>) -> Keyset<&str> {
        Keyset {
            subscribe_key: "demo",
            publish_key: Some("demo"),
            secret_key,
        }
    }

    fn client(transport: &MockTransport) -> Client {
        PubNubClientBuilder::with_transport(transport.clone())
            .with_keyset(keyset(None))
            .with_user_id("user")
            .build()
            .unwrap()
    }

    /// Error of each operation, asynchronous and blocking.
    async fn errors(client: &Client, channel_group: &str) -> Vec<PubNubError> {
        let add = || {
            client
                .add_channels_to_channel_group(channel_group)
                .channels(["son"])
        };
        let remove = || {
            client
                .remove_channels_from_channel_group(channel_group)
                .channels(["son"])
        };
        let list = || client.list_channels_in_channel_group(channel_group);
        let delete = || client.delete_channel_group(channel_group);

        vec![
            add().execute().await.unwrap_err(),
            add().execute_blocking().unwrap_err(),
            remove().execute().await.unwrap_err(),
            remove().execute_blocking().unwrap_err(),
            list().execute().await.unwrap_err(),
            list().execute_blocking().unwrap_err(),
            delete().execute().await.unwrap_err(),
            delete().execute_blocking().unwrap_err(),
        ]
    }

    fn assert_invalid_argument(error: PubNubError, expected_message: &str) {
        let PubNubError::API {
            status: 400,
            message,
            response: None,
            ..
        } = &error
        else {
            panic!("Unexpected error: {error:?}");
        };
        assert!(message.contains(expected_message), "{message}");
    }

    #[tokio::test]
    async fn add_channels() {
        let transport = MockTransport::new(200, SUCCESS);
        let request = || {
            client(&transport)
                .add_channels_to_channel_group("family")
                .channels(["son", "daughter"])
        };

        assert_eq!(request().execute().await, Ok(AddChannelsResult));
        assert_eq!(request().execute_blocking(), Ok(AddChannelsResult));

        let expected = (PATH.into(), Some("son,daughter".into()), None);
        assert_eq!(transport.sent(), [expected.clone(), expected]);
    }

    #[tokio::test]
    async fn remove_channels() {
        let transport = MockTransport::new(200, SUCCESS);
        let request = || {
            client(&transport)
                .remove_channels_from_channel_group("family")
                .channels(["son", "daughter"])
        };

        assert_eq!(request().execute().await, Ok(RemoveChannelsResult));
        assert_eq!(request().execute_blocking(), Ok(RemoveChannelsResult));

        let expected = (PATH.into(), None, Some("son,daughter".into()));
        assert_eq!(transport.sent(), [expected.clone(), expected]);
    }

    #[tokio::test]
    async fn list_channels() {
        let transport = MockTransport::new(200, LIST);
        let request = || client(&transport).list_channels_in_channel_group("family");

        let result = request().execute().await.unwrap();
        assert_eq!(result.channels, ["son", "daughter"]);
        assert_eq!(result.len(), 2);
        assert_eq!(request().execute_blocking(), Ok(result));

        let expected = (PATH.into(), None, None);
        assert_eq!(transport.sent(), [expected.clone(), expected]);
    }

    #[tokio::test]
    async fn delete_channel_group() {
        let transport = MockTransport::new(200, SUCCESS);
        let request = || client(&transport).delete_channel_group("family");

        assert_eq!(request().execute().await, Ok(DeleteChannelGroupResult));
        assert_eq!(request().execute_blocking(), Ok(DeleteChannelGroupResult));

        let expected = (format!("{PATH}/remove"), None, None);
        assert_eq!(transport.sent(), [expected.clone(), expected]);
    }

    #[test_case(r#"{"status":200,"payload":{"channels":[],"group":"family"},"service":"channel-registry","error":false}"#, &[] ; "empty group")]
    #[test_case(r#"{"status":200,"message":"OK","payload":{"channels":["son"],"group":"family"},"service":"channel-registry","error":false}"#, &["son"] ; "response with message")]
    #[tokio::test]
    async fn parse_list_channels_response(body: &'static str, expected: &[&str]) {
        let result = client(&MockTransport::new(200, body))
            .list_channels_in_channel_group("family")
            .execute()
            .await
            .unwrap();

        assert_eq!(result.channels, expected);
    }

    #[test]
    fn accept_lists_of_channels_of_different_types() {
        let names = ["son", "daughter"];
        let strings: Vec<String> = names.iter().map(|name| name.to_string()).collect();
        let client = client(&MockTransport::new(200, SUCCESS));
        let add = || client.add_channels_to_channel_group("family");
        let remove = || client.remove_channels_from_channel_group("family");

        for builder in [
            add().channels(names),
            add().channels(&names),
            add().channels(names.to_vec()),
            add().channels(strings.clone()),
            add().channels(&strings),
            add().channels(strings.as_slice()),
        ] {
            assert_eq!(builder.channels.as_ref(), Some(&strings));
        }
        for builder in [
            remove().channels(names),
            remove().channels(&names),
            remove().channels(names.to_vec()),
            remove().channels(strings.clone()),
            remove().channels(&strings),
            remove().channels(strings.as_slice()),
        ] {
            assert_eq!(builder.channels.as_ref(), Some(&strings));
        }
    }

    #[test]
    fn refuse_empty_vec_of_channels() {
        let client = client(&MockTransport::new(200, SUCCESS));
        let add = client.add_channels_to_channel_group("family");
        let remove = client.remove_channels_from_channel_group("family");

        assert!(add.channels(Vec::<String>::new()).build().is_err());
        assert!(remove.channels(Vec::<String>::new()).build().is_err());
    }

    #[tokio::test]
    async fn use_last_provided_channels() {
        let transport = MockTransport::new(200, SUCCESS);
        client(&transport)
            .add_channels_to_channel_group("family")
            .channels(["son"])
            .channels(["daughter"])
            .execute()
            .await
            .unwrap();

        assert_eq!(transport.sent()[0].1.as_deref(), Some("daughter"));
    }

    #[tokio::test]
    async fn not_split_long_list_of_channels() {
        let transport = MockTransport::new(200, SUCCESS);
        let channels: Vec<String> = (0..201).map(|idx| format!("ch{idx}")).collect();
        client(&transport)
            .add_channels_to_channel_group("family")
            .channels(channels.clone())
            .execute()
            .await
            .unwrap();

        assert_eq!(transport.sent().len(), 1);
        assert_eq!(transport.sent()[0].1, Some(channels.join(",")));
    }

    #[cfg(feature = "reqwest")]
    #[tokio::test]
    async fn encode_names() {
        use crate::transport::TransportReqwest;
        use wiremock::{matchers::any, Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(any())
            .respond_with(ResponseTemplate::new(200).set_body_string(SUCCESS))
            .mount(&server)
            .await;
        let mut transport = TransportReqwest::new();
        transport.set_hostname(server.uri());
        let client = PubNubClientBuilder::with_transport(transport)
            .with_keyset(keyset(None))
            .with_user_id("user")
            .build()
            .unwrap();
        let channels = ["a b/c?".to_string(), "50%+ü".to_string()];

        client
            .add_channels_to_channel_group("my family/1,2")
            .channels(channels.clone())
            .execute()
            .await
            .unwrap();
        client
            .remove_channels_from_channel_group("my family/1,2")
            .channels(channels)
            .execute()
            .await
            .unwrap();

        let requests = server.received_requests().await.unwrap();
        for (request, parameter) in requests.iter().zip(["add", "remove"]) {
            assert_eq!(
                request.url.path(),
                "/v1/channel-registration/sub-key/demo/channel-group/my%20family%2F1%2C2"
            );
            let expected = format!("{parameter}=a%20b%2Fc%3F,50%25%2B%C3%BC");
            let query = request.url.query().unwrap();
            assert!(query.split('&').any(|part| part == expected), "{query}");
        }
        assert_eq!(requests.len(), 2);
    }

    #[tokio::test]
    async fn not_send_when_channel_group_is_empty() {
        let transport = MockTransport::new(200, SUCCESS);

        for error in errors(&client(&transport), "").await {
            assert_invalid_argument(error, "Channel group name should not be empty");
        }
        assert!(transport.sent().is_empty());
    }

    #[tokio::test]
    async fn not_send_when_subscribe_key_is_empty() {
        let transport = MockTransport::new(200, SUCCESS);
        let client = PubNubClientBuilder::with_transport(transport.clone())
            .with_keyset(Keyset {
                subscribe_key: "",
                ..keyset(None)
            })
            .with_user_id("user")
            .build()
            .unwrap();

        for error in errors(&client, "family").await {
            assert_invalid_argument(error, "'subscribe_key' is empty");
        }
        assert!(transport.sent().is_empty());
    }

    #[test_case(None, "At least one channel should be provided" ; "no list")]
    #[test_case(Some(&[]), "At least one channel should be provided" ; "empty list")]
    #[test_case(Some(&["son", ""]), "Channel names should not be empty" ; "empty name")]
    #[tokio::test]
    async fn not_send_when_channels_are_missing(channels: Option<&[&str]>, message: &str) {
        let transport = MockTransport::new(200, SUCCESS);
        let add = || {
            let builder = client(&transport).add_channels_to_channel_group("family");
            match channels {
                Some(names) => builder.channels(names),
                None => builder,
            }
        };
        let remove = || {
            let builder = client(&transport).remove_channels_from_channel_group("family");
            match channels {
                Some(names) => builder.channels(names),
                None => builder,
            }
        };

        for error in [
            add().execute().await.unwrap_err(),
            add().execute_blocking().unwrap_err(),
            remove().execute().await.unwrap_err(),
            remove().execute_blocking().unwrap_err(),
        ] {
            assert_invalid_argument(error, message);
        }
        assert!(transport.sent().is_empty());
    }

    #[tokio::test]
    async fn return_service_error() {
        let transport = MockTransport::new(403, FORBIDDEN);

        for error in errors(&client(&transport), "family").await {
            let PubNubError::API {
                status: 403,
                message,
                service,
                affected_channels,
                affected_channel_groups,
                response: Some(response),
            } = error
            else {
                panic!("Unexpected error: {error:?}");
            };
            assert!(message.starts_with("Forbidden"), "{message}");
            assert_eq!(service.as_deref(), Some("Access Manager"));
            assert_eq!(affected_channels, Some(vec!["son".into()]));
            assert_eq!(affected_channel_groups, Some(vec!["family".into()]));
            assert_eq!(response.status, 403);
        }
    }

    #[tokio::test]
    async fn send_auth_token() {
        let transport = MockTransport::new(200, LIST);
        let client = client(&transport);
        client.set_token("token");
        let request = || client.list_channels_in_channel_group("family");

        request().execute().await.unwrap();
        request().execute_blocking().unwrap();

        assert_eq!(transport.sent().len(), 2);
        for request in transport.requests.lock().iter() {
            assert_eq!(request.query_parameters["auth"], "token");
            assert!(!request.query_parameters.contains_key("signature"));
        }
    }

    #[cfg(feature = "std")]
    #[tokio::test]
    async fn sign_request_with_secret_key() {
        let transport = MockTransport::new(200, SUCCESS);
        let client = PubNubClientBuilder::with_transport(transport.clone())
            .with_keyset(keyset(Some("secret")))
            .with_user_id("user")
            .build()
            .unwrap();
        let request = || {
            client
                .add_channels_to_channel_group("family")
                .channels(["son"])
        };

        request().execute().await.unwrap();
        request().execute_blocking().unwrap();

        assert_eq!(transport.sent().len(), 2);
        for request in transport.requests.lock().iter() {
            assert!(request.query_parameters["signature"].starts_with("v2."));
            assert!(request.query_parameters.contains_key("timestamp"));
        }
    }

    #[cfg(feature = "std")]
    mod retry {
        use super::*;
        use crate::{
            core::{
                retry_policy::Endpoint,
                runtime::{Runtime, RuntimeSupport},
                RequestRetryConfiguration,
            },
            dx::pubnub_client::PubNubClientKeySetBuilder,
            lib::core::future::Future,
        };
        use test_case::test_case;

        const UNAVAILABLE: &str =
            r#"{"status":503,"message":"Unavailable","service":"channel-registry","error":true}"#;

        /// Runtime which doesn't wait between attempts.
        #[derive(Clone, Copy)]
        struct NoDelayRuntime;

        #[async_trait::async_trait]
        impl Runtime for NoDelayRuntime {
            fn spawn<R>(&self, future: impl Future<Output = R> + Send + 'static)
            where
                R: Send + 'static,
            {
                tokio::spawn(future);
            }

            async fn sleep(self, _delay: u64) {}

            async fn sleep_microseconds(self, _delay: u64) {}
        }

        fn linear(excluded_endpoints: Option<Vec<Endpoint>>) -> RequestRetryConfiguration {
            RequestRetryConfiguration::Linear {
                delay: 2,
                max_retry: 2,
                excluded_endpoints,
            }
        }

        /// Asynchronous operations send `attempts` requests, and blocking ones
        /// are never retried.
        #[test_case(None, 1 ; "not by default")]
        #[test_case(Some(linear(None)), 3 ; "when configured")]
        #[test_case(Some(linear(Some(vec![Endpoint::ChannelGroups]))), 1 ; "not when excluded")]
        #[tokio::test]
        async fn failed_request(configuration: Option<RequestRetryConfiguration>, attempts: usize) {
            let transport = MockTransport::new(503, UNAVAILABLE);
            let mut builder = PubNubClientKeySetBuilder {
                transport: transport.clone(),
                deserializer: DeserializerSerde,
                runtime: RuntimeSupport::new(Arc::new(NoDelayRuntime)),
            }
            .with_keyset(keyset(None))
            .with_user_id("user");
            if let Some(configuration) = configuration {
                builder = builder.with_retry_configuration(configuration);
            }

            errors(&builder.build().unwrap(), "family").await;

            let requests = transport.sent();
            let count = |expected: &(String, Option<String>, Option<String>)| {
                requests.iter().filter(|sent| *sent == expected).count()
            };
            for operation in [
                (PATH.into(), Some("son".into()), None),
                (PATH.into(), None, Some("son".into())),
                (PATH.into(), None, None),
                (format!("{PATH}/remove"), None, None),
            ] {
                assert_eq!(count(&operation), attempts + 1, "{operation:?}");
            }
        }
    }
}
