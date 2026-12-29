//! Asks the model on this computer, or an online one if the person chose that.
//! Without internet it goes back to this computer by itself.

use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use tokio::sync::watch;

use super::engine::Engine;
use super::{conversation, text, Ending, Lines};
use crate::screen::Picture;
use crate::secrets;
use crate::settings::Settings;
use crate::storage::Message;

#[derive(Clone)]
pub struct Ai {
    engine: Arc<Engine>,
    model: String,
    online: Option<Service>,
    keep_ready: bool,
    name: String,
    about: String,
}

/// Anything that speaks the common "OpenAI" format: the engine on this computer, Google,
/// OpenRouter, Hack Club AI and more.
#[derive(Clone)]
pub struct Service {
    client: reqwest::Client,
    address: String,
    model: String,
    key: String,
    here: bool,
    /// It has a graphics card or a data centre behind it.
    quick: bool,
}

enum Trouble {
    /// No internet, or the service didn't answer.
    Unreachable,
    Refused(String),
}

impl Ai {
    pub fn new(engine: Arc<Engine>, settings: &Settings) -> Result<Self, String> {
        let online = if settings.get("ai") == "online" {
            let (address, model) = (settings.get("online_address"), settings.get("online_model"));
            if address.is_empty() || model.is_empty() {
                return Err(
                    "Choose an online service and model in Settings, or use this PC.".into(),
                );
            }
            let key = secrets::read("ai").ok_or("Add your online AI key in Settings.")?;
            let client = reqwest::Client::builder()
                .https_only(true)
                .build()
                .map_err(text)?;
            let address = address.trim_end_matches('/').to_string();
            Some(Service {
                client,
                address,
                model: model.into(),
                key,
                here: false,
                quick: true,
            })
        } else {
            None
        };
        let (model, keep_ready) = (settings.get("model").to_string(), settings.on("keep_ready"));
        Ok(Self {
            engine,
            model,
            online,
            keep_ready,
            name: settings.get("name").into(),
            about: String::new(),
        })
    }

    /// Tells it what the person asked Jack to remember, for conversations.
    pub fn knowing(self, about: String) -> Self {
        Self { about, ..self }
    }

    /// Call as soon as a question is likely. Always follow with `rest`, asked or not.
    pub async fn warm_up(&self) {
        if self.online.is_none() {
            let _ = self.engine.get(&self.model).await;
        }
    }

    pub fn is_online(&self) -> bool {
        self.online.is_some()
    }

    /// Asks one question, with or without pictures, and gets back data in a fixed shape.
    pub async fn ask_json<T: DeserializeOwned>(
        &self,
        prompt: &str,
        pictures: &[String],
        shape: Value,
    ) -> Result<T, String> {
        self.ask_shaped(prompt, pictures, shape, 0.0).await
    }

    /// The same, but free to wander. For ideas, where the most obvious answer is no help.
    pub async fn brainstorm<T: DeserializeOwned>(
        &self,
        prompt: &str,
        pictures: &[String],
        shape: Value,
    ) -> Result<T, String> {
        self.ask_shaped(prompt, pictures, shape, 0.8).await
    }

    async fn ask_shaped<T: DeserializeOwned>(
        &self,
        prompt: &str,
        pictures: &[String],
        shape: Value,
        temperature: f32,
    ) -> Result<T, String> {
        let mut content = vec![json!({ "type": "text", "text": prompt })];
        content.extend(pictures.iter().map(|p| show(p)));
        let messages = vec![json!({ "role": "user", "content": content })];
        let extra = json!({
            "temperature": temperature, "max_tokens": 1500,
            "response_format": { "type": "json_schema", "json_schema": { "name": "answer", "schema": shape } }
        });
        if let Some(online) = &self.online {
            match online.ask(messages.clone(), extra.clone(), 1, |_| ()).await {
                Ok(answer) => return read_json(&answer),
                Err(Trouble::Refused(why)) => return Err(why),
                Err(Trouble::Unreachable) => {} // carry on with this computer
            }
        }
        let answer = self.ask_here(messages, extra, None).await?;
        read_json(&answer)
    }

    /// Asks the model on this computer. Now and then an answer never begins: then it asks once
    /// more, and only after that starts the engine again. Not once the person has seen part of
    /// the answer.
    async fn ask_here(
        &self,
        messages: Vec<Value>,
        extra: Value,
        mut on_text: Option<&mut (dyn FnMut(&str) + Send)>,
    ) -> Result<String, String> {
        let mut seen = false;
        for attempt in 1..=3 {
            let show = |piece: &str| {
                if let Some(on_text) = on_text.as_mut() {
                    seen = true;
                    on_text(piece);
                }
            };
            let (local, in_use) = self.engine.get(&self.model).await?;
            // Another app may have filled the graphics card. Then it is slow, not broken.
            let slack = [1, 4, 10][attempt - 1];
            match local
                .ask(messages.clone(), extra.clone(), slack, show)
                .await
            {
                Ok(answer) => return Ok(answer),
                Err(Trouble::Refused(why)) => return Err(why),
                Err(Trouble::Unreachable) => {
                    drop(in_use);
                    if attempt > 1 || seen {
                        self.engine.give_up().await;
                    }
                    if seen {
                        return Err("The answer was cut off. Try again.".into());
                    }
                }
            }
        }
        Err("The AI on this computer keeps stopping. Close a heavy app and try again.".into())
    }

    /// Answers a conversation piece by piece. Ends at once when `stop` changes.
    pub async fn chat(
        &self,
        history: &[Message],
        picture: Option<Picture>,
        mut stop: watch::Receiver<u64>,
        mut on_text: impl FnMut(&str) + Send,
    ) -> Result<Ending, String> {
        let mut messages = conversation(history, &self.name, &self.about);
        // The picture belongs to the newest message only.
        if let (Some(p), Some(last)) = (&picture, messages.last_mut()) {
            last["content"] =
                json!([{ "type": "text", "text": last["content"] }, show(&p.png_base64)]);
        }
        let answer = async {
            if let Some(online) = &self.online {
                match online
                    .ask(messages.clone(), json!({}), 1, &mut on_text)
                    .await
                {
                    Ok(_) => return Ok(Ending::Finished),
                    Err(Trouble::Refused(why)) => return Err(why),
                    Err(Trouble::Unreachable) => {}
                }
            }
            self.ask_here(messages, json!({}), Some(&mut on_text))
                .await?;
            Ok(Ending::Finished)
        };
        // Dropping the answer closes the connection, which makes the model stop too.
        tokio::select! {
            _ = stop.changed() => Ok(Ending::Stopped),
            a = answer => a,
        }
    }

    /// Gives all graphics memory back to other apps, unless the person wants Jack kept ready.
    pub async fn rest(&self) {
        if !self.keep_ready {
            self.engine.stop().await;
        }
    }
}

fn show(png_base64: &str) -> Value {
    json!({ "type": "image_url", "image_url": { "url": format!("data:image/png;base64,{png_base64}") } })
}

impl Service {
    /// The engine on this computer.
    pub fn here(address: String, key: String, quick: bool) -> Self {
        // no_proxy: these requests must never leave this computer.
        let client = reqwest::Client::builder()
            .no_proxy()
            // A fresh connection each time: an old one can hang when the engine has dropped it.
            .pool_max_idle_per_host(0)
            .build()
            .expect("HTTP client");
        Self {
            client,
            address: format!("{address}/v1"),
            model: "jack".into(),
            key,
            here: true,
            quick,
        }
    }

    pub async fn is_up(&self) -> bool {
        let health = self.address.replace("/v1", "/health");
        let reply = self
            .client
            .get(health)
            .timeout(Duration::from_secs(2))
            .send()
            .await;
        reply.is_ok_and(|r| r.status().is_success())
    }

    /// Sends the messages and passes the answer on as it is written.
    async fn ask(
        &self,
        messages: Vec<Value>,
        extra: Value,
        slack: u64,
        mut on_text: impl FnMut(&str),
    ) -> Result<String, Trouble> {
        let mut body = json!({ "model": self.model, "messages": messages, "stream": true });
        if self.here {
            // How this model's makers say it should be run.
            body["temperature"] = json!(1);
            body["top_k"] = json!(20);
            body["top_p"] = json!(0.95);
            // In a lesson the names of buttons must be repeated exactly.
            let chatting = extra.get("response_format").is_none();
            let ideas = extra["temperature"].as_f64().is_some_and(|t| t > 0.0);
            body["presence_penalty"] = json!(if chatting {
                1.5
            } else if ideas {
                0.8
            } else {
                0.0
            });
            body["chat_template_kwargs"] = json!({ "enable_thinking": false });
        }
        if let (Some(body), Value::Object(extra)) = (body.as_object_mut(), extra) {
            body.extend(extra);
        }
        let request = self
            .client
            .post(format!("{}/chat/completions", self.address))
            .bearer_auth(&self.key);
        let request = request.json(&body).timeout(Duration::from_secs(180)).send();
        // The engine normally begins within a second or two. A computer without a graphics card
        // needs longer to look at a picture.
        let patience = Duration::from_secs(match (self.here, self.quick) {
            (true, true) => 7 * slack,
            (_, true) => 25,
            _ => 170,
        });
        let began = std::time::Instant::now();
        let reply = tokio::time::timeout(patience, request).await;
        #[cfg(debug_assertions)]
        if !matches!(reply, Ok(Ok(_))) {
            println!("    AI TROUBLE after {:?}: {reply:?}", began.elapsed());
        }
        let reply = reply
            .ok()
            .and_then(Result::ok)
            .ok_or(Trouble::Unreachable)?;
        if !reply.status().is_success() {
            let status = reply.status().as_u16();
            let data: Value = reply.json().await.unwrap_or_default();
            return Err(Trouble::Refused(self.explain(status, &data)));
        }

        let mut answer = String::new();
        let mut whole = false;
        let mut stream = reply.bytes_stream();
        let mut lines = Lines::default();
        loop {
            let next = tokio::time::timeout(patience, stream.next()).await;
            let bytes = match next {
                Ok(None) => break,
                Ok(Some(Ok(bytes))) => bytes,
                trouble => {
                    #[cfg(debug_assertions)]
                    println!("    AI CUT OFF after {:?}: {trouble:?}", began.elapsed());
                    let _ = (trouble, began);
                    return Err(Trouble::Unreachable);
                }
            };
            for line in lines.add(&bytes) {
                whole |= line.starts_with(b"data: [DONE]");
                if let Some(piece) = read_piece(&line) {
                    on_text(&piece);
                    answer += &piece;
                }
            }
        }
        // A whole answer always ends by saying so.
        if !whole {
            return Err(Trouble::Unreachable);
        }
        if answer.is_empty() {
            return Err(Trouble::Refused(
                "The AI sent an empty answer. Try again.".into(),
            ));
        }
        Ok(answer)
    }

    fn explain(&self, status: u16, data: &Value) -> String {
        let why = data["error"]["message"]
            .as_str()
            .unwrap_or("no reason given");
        let why: String = why.chars().take(200).collect();
        match status {
            _ if self.here => format!("The AI on this computer reported a problem: {why}"),
            401 | 403 => "The online AI refused your key. Check it in Settings.".into(),
            402 => "Your online AI account is out of credit.".into(),
            404 => format!("The online AI doesn't know the model “{}”.", self.model),
            429 => {
                "The online AI says you've reached its limit. Wait a little, or use this PC.".into()
            }
            500.. => "The online AI is having trouble. Try again, or use this PC.".into(),
            code => format!("The online AI said no ({code}): {why}"),
        }
    }
}

/// The new words in one line of a streamed answer.
fn read_piece(line: &[u8]) -> Option<String> {
    let data: Value = serde_json::from_slice(line.strip_prefix(b"data:")?).ok()?;
    let words = data["choices"][0]["delta"]["content"].as_str()?;
    (!words.is_empty()).then(|| words.to_string())
}

/// Some services wrap the data in other words, so take from the first { to the last }.
fn read_json<T: DeserializeOwned>(answer: &str) -> Result<T, String> {
    let part = answer
        .find('{')
        .zip(answer.rfind('}'))
        .and_then(|(a, b)| answer.get(a..=b));
    part.and_then(|p| serde_json::from_str(p).ok())
        .ok_or("The model's answer made no sense.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_is_found_inside_other_words() {
        #[derive(serde::Deserialize)]
        struct A {
            x: i32,
        }
        assert_eq!(read_json::<A>("```json\n{\"x\": 3}\n```").unwrap().x, 3);
        assert!(read_json::<A>("sorry").is_err());
        assert!(read_json::<A>("} {").is_err());
    }

    #[test]
    fn streamed_words_are_read_and_everything_else_ignored() {
        let line = r#"data: {"choices":[{"delta":{"content":"Hi"}}]}"#;
        assert_eq!(read_piece(line.as_bytes()).as_deref(), Some("Hi"));
        for other in [
            "data: [DONE]\n",
            ": keep-alive\n",
            "\n",
            r#"data: {"choices":[{"delta":{}}]}"#,
            r#"data: {"choices":[]}"#,
        ] {
            assert_eq!(read_piece(other.as_bytes()), None, "{other}");
        }
    }
}
