#![cfg(all(feature = "response-types", feature = "chat-completion-types"))]

use async_openai::types::chat::{
    ChatCompletionRequestSystemMessageArgs, ChatCompletionRequestUserMessageArgs,
    CreateChatCompletionRequestArgs,
};
use async_openai::types::responses::{CreateResponseArgs, InputParam};

#[test]
fn responses_request_includes_store_messages() {
    let req = CreateResponseArgs::default()
        .model("grok-latest")
        .input(InputParam::Text("hi".into()))
        .store_messages(true)
        .build()
        .expect("build CreateResponse");

    let json = serde_json::to_string(&req).unwrap();
    assert!(json.contains("\"store_messages\":true"));
    assert!(!json.contains("\"store\":true"));
}

#[test]
fn chat_request_includes_store_messages() {
    let req = CreateChatCompletionRequestArgs::default()
        .model("grok-latest")
        .messages([
            ChatCompletionRequestSystemMessageArgs::default()
                .content("You are a helper")
                .build()
                .unwrap()
                .into(),
            ChatCompletionRequestUserMessageArgs::default()
                .content("hello")
                .build()
                .unwrap()
                .into(),
        ])
        .store_messages(true)
        .build()
        .expect("build CreateChatCompletionRequest");

    let json = serde_json::to_string(&req).unwrap();
    assert!(json.contains("\"store_messages\":true"));
    assert!(!json.contains("\"store\":true"));
}
