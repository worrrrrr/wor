use wor_agent::provider::{ProviderOptions, build};

#[test]
fn builds_deepseek_and_ollama_without_network() {
    let deepseek = build(&ProviderOptions {
        provider: "deepseek".into(),
        api_key: Some("test".into()),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(deepseek.model, "deepseek-chat");
    assert!(deepseek.client.supports_native_tools());

    let ollama = build(&ProviderOptions {
        provider: "ollama".into(),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(ollama.model, "qwen2.5-coder:7b");
}

#[test]
fn rejects_unknown_and_incomplete_custom() {
    let err = build(&ProviderOptions { provider: "nope".into(), ..Default::default() });
    assert!(err.is_err());
    let err = build(&ProviderOptions { provider: "custom".into(), ..Default::default() });
    assert!(err.is_err());
}
