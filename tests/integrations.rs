use basalt_bedrock::{
    integrations::{EventKind, Webhook},
    Config,
};

const FILE_MULTIPLE_COMPLEX: &str = include_str!("./events-multiple-complex.toml");
const FILE_MULTIPLE_SIMPLE: &str = include_str!("./events-multiple-simple.toml");
const FILE_SINGLE_COMPLEX: &str = include_str!("./events-single-complex.toml");
const FILE_SINGLE_SIMPLE: &str = include_str!("./events-single-simple.toml");
const ONE_FILE: &str = include_str!("../examples/one.toml");

#[test]
fn parse_empty_integration_settings() -> miette::Result<()> {
    let config = Config::from_str(ONE_FILE, Some("one.toml"))?;
    assert_eq!(config.integrations.event_handlers.len(), 0);
    assert_eq!(config.integrations.webhooks.len(), 0);
    Ok(())
}

#[test]
fn parse_multiple_complex() -> miette::Result<()> {
    let config = Config::from_str(FILE_MULTIPLE_COMPLEX, Some("events-multiple-complex.toml"))?;
    assert_eq!(config.integrations.event_handlers.len(), 0);
    assert_eq!(config.integrations.webhooks.len(), 2);
    let filtered = &config.integrations.webhooks[0];
    assert_eq!(filtered.endpoint().as_str(), "http://localhost:9090/");
    assert!(filtered.has_event(EventKind::OnComplete));
    assert!(filtered.has_event(EventKind::OnPause));
    assert!(!filtered.has_event(EventKind::OnUnpause));
    assert!(config.integrations.webhooks[1].has_event(EventKind::OnUnpause));
    Ok(())
}

#[test]
fn parse_multiple_simple() -> miette::Result<()> {
    let config = Config::from_str(FILE_MULTIPLE_SIMPLE, Some("events-multiple-simple.toml"))?;
    assert_eq!(config.integrations.event_handlers.len(), 0);
    assert_eq!(config.integrations.webhooks.len(), 3);
    Ok(())
}

#[test]
fn parse_single_simple() -> miette::Result<()> {
    let config = Config::from_str(FILE_SINGLE_SIMPLE, Some("events-single-simple.toml"))?;
    assert_eq!(config.integrations.event_handlers.len(), 1);
    assert_eq!(config.integrations.webhooks.len(), 1);
    let webhook = &config.integrations.webhooks[0];
    assert_eq!(webhook.endpoint().as_str(), "http://localhost:8080/");
    assert!(webhook.has_event(EventKind::OnPause));
    Ok(())
}

#[test]
fn parse_single_complex() -> miette::Result<()> {
    let config = Config::from_str(FILE_SINGLE_COMPLEX, Some("events-single-complex.toml"))?;
    assert_eq!(config.integrations.event_handlers.len(), 1);
    assert_eq!(config.integrations.webhooks.len(), 1);
    Ok(())
}

#[test]
fn ignore_unknown_webhook_events() -> miette::Result<()> {
    let source = FILE_MULTIPLE_COMPLEX.replace(
        r#"["onComplete", "onPause"]"#,
        r#"["onFutureEvent", "onPause", "onPause"]"#,
    );
    let config = Config::from_str(&source, Some("events-multiple-complex.toml"))?;
    let webhook = &config.integrations.webhooks[0];
    assert!(webhook.has_event(EventKind::OnPause));
    assert!(!webhook.has_event(EventKind::OnComplete));
    assert_eq!(
        serde_json::to_value(webhook).unwrap()["events"],
        serde_json::json!(["onPause"]),
    );

    let webhook: Webhook = serde_json::from_value(serde_json::json!({
        "endpoint": "https://example.com/",
        "events": ["onFutureEvent"],
    }))
    .unwrap();
    assert!(webhook.is_granular());
    assert!(!webhook.has_event(EventKind::OnPause));
    Ok(())
}

#[test]
fn reject_malformed_webhook_events() {
    let result = serde_json::from_value::<Webhook>(serde_json::json!({
        "endpoint": "https://example.com/",
        "events": "onPause",
    }));
    assert!(result.is_err());
}
