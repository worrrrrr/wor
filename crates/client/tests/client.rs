use serde_json::json;
use wor_client::{ChatMessage, OpenAiConfig, ToolCall, chat_url, parse_chat_response, request_body};
use wor_core::ToolSpec;

#[test]
fn request_shape_is_stable() {
    let config = OpenAiConfig::new("https://api.example.com/v1/", "key", "model-x");
    assert_eq!(chat_url(&config.base_url), "https://api.example.com/v1/chat/completions");
    let messages = vec![ChatMessage::system("sys"), ChatMessage::user("hi")];
    let tools = vec![ToolSpec::string_arg("read_file", "read")];
    let body = request_body(&config, &messages, &tools);
    assert_eq!(body["model"], "model-x");
    assert_eq!(body["messages"][1]["content"], "hi");
    assert_eq!(body["tools"][0]["function"]["name"], "read_file");
}

#[test]
fn tool_messages_use_provider_shape() {
    let config = OpenAiConfig::new("http://x", "k", "m");
    let call = ToolCall { id: "call_1".into(), name: "read_file".into(), arguments: "{\"args\":\"a.rs\"}".into() };
    let messages = vec![
        ChatMessage::assistant_tools("", vec![call]),
        ChatMessage::tool_result("call_1", "fn main"),
    ];
    let body = request_body(&config, &messages, &[]);
    assert_eq!(body["messages"][0]["tool_calls"][0]["function"]["name"], "read_file");
    assert_eq!(body["messages"][1]["role"], "tool");
    assert_eq!(body["messages"][1]["tool_call_id"], "call_1");
}

#[test]
fn native_tool_response_is_parsed() {
    let value = json!({
        "choices": [{"message": {
            "content": null,
            "tool_calls": [
                {"id": "c1", "type": "function", "function": {"name": "read_file", "arguments": "{\"args\":\"src/main.rs\"}"}}
            ]
        }}]
    });
    let response = parse_chat_response(&value).unwrap();
    assert_eq!(response.tool_calls.len(), 1);
    assert_eq!(response.tool_calls[0].name, "read_file");
    assert!(response.tool_calls[0].arguments.contains("src/main.rs"));
}

#[test]
fn empty_key_is_rejected() {
    assert!(wor_client::OpenAiClient::new(OpenAiConfig::new("http://x", " ", "m")).is_err());
}

#[test]
fn anthropic_request_and_response_shape() {
    use wor_client::anthropic::{messages_url, parse_response, request_body, AnthropicConfig};
    let config = AnthropicConfig::new("https://api.anthropic.com/v1/", "key", "claude-x");
    assert_eq!(messages_url(&config.base_url), "https://api.anthropic.com/v1/messages");
    let messages = vec![ChatMessage::system("sys"), ChatMessage::user("hi")];
    let body = request_body(&config, &messages);
    assert_eq!(body["system"], "sys");
    assert_eq!(body["messages"][0]["role"], "user");
    let value = json!({"content": [{"type": "text", "text": "hello"}]});
    assert_eq!(parse_response(&value).unwrap(), "hello");
}
