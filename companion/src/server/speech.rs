use crate::http::{Request, Response};
use crate::tts;

// Speech
pub(super) fn speak(request: &Request) -> Response {
    let body = serde_json::from_slice::<serde_json::Value>(&request.body).unwrap_or_default();
    let text = body["text"].as_str().unwrap_or_default();
    let voice = body["voice"].as_str().unwrap_or_default();
    if text.trim().is_empty() {
        return Response::text(400, "Expected a text");
    }
    match tts::synthesize(text, voice) {
        Ok(audio) => Response::new(200, "audio/wav", audio),
        Err(error) => {
            eprintln!("Text-to-speech failed: {error}");
            Response::text(500, "Text-to-speech failed")
        }
    }
}
