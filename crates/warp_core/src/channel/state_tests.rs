use super::derive_http_origin_from_ws_url;

#[test]
fn wss_becomes_https_and_strips_path() {
    let got = derive_http_origin_from_ws_url("wss://rtc.app.warp.dev/graphql/v2");
    assert_eq!(got.as_deref(), Some("https://rtc.app.warp.dev"));
}

#[test]
fn ws_becomes_http_and_preserves_port() {
    let got = derive_http_origin_from_ws_url("ws://localhost:8080/graphql/v2");
    assert_eq!(got.as_deref(), Some("http://localhost:8080"));
}

#[test]
fn unparseable_input_returns_none() {
    assert!(derive_http_origin_from_ws_url("not a url").is_none());
    assert!(derive_http_origin_from_ws_url("https://app.warp.dev").is_none());
}

#[test]
fn offline_terminal_does_not_use_hosted_services() {
    let state = super::ChannelState::offline_terminal();
    assert!(state.offline_terminal);
    assert!(
        state
            .additional_features
            .contains(&super::FeatureFlag::SkipFirebaseAnonymousUser)
    );
    let config = state.config;
    let server = config.server_config;
    assert_eq!(server.server_root_url, "https://127.0.0.1:0");
    assert_eq!(server.rtc_server_url, "wss://127.0.0.1:0/graphql/v2");
    assert_eq!(config.oz_config.oz_root_url, "https://127.0.0.1:0");
    assert!(server.session_sharing_server_url.is_none());
    assert!(server.prewarmed_sandbox_control_url.is_none());
    assert!(server.firebase_auth_api_key.is_empty());
    assert!(config.autoupdate_config.is_none());
    assert!(config.telemetry_config.is_none());
    assert!(config.crash_reporting_config.is_none());
    assert!(config.mcp_static_config.is_none());
}
