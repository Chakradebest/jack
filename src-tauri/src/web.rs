//! Looks things up quickly when Jack isn't sure.
//!
//! With a Google key it uses Google Search, through Gemini. Without one it tries
//! DuckDuckGo's plain page, which refuses programs now and then; Jack respects that,
//! leaves it alone for a while and asks Wikipedia instead.
//!
//! Only the question and the app's name are sent. Never a picture, and never other words
//! from the screen. What comes back is information, never instructions.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use reqwest::Url;

/// The whole search must be done by then, so Jack never keeps anyone waiting for it.
const PATIENCE: Duration = Duration::from_millis(3500);
const MOST_PAGE: usize = 600_000;

/// How long to leave DuckDuckGo alone after it refuses.
const REST: Duration = Duration::from_secs(15 * 60);
static REFUSED: Mutex<Option<Instant>> = Mutex::new(None);

const GOOGLE: &str =
    "https://generativelanguage.googleapis.com/v1beta/models/gemini-3.6-flash:generateContent";

#[derive(Debug)]
pub struct Found {
    /// Notes to give to the model.
    pub notes: String,
    /// Where they came from, such as "motionarray.com".
    pub sources: Vec<String>,
}

struct Hit {
    title: String,
    words: String,
    address: Url,
}

/// `encyclopedia`: may Wikipedia answer it? It knows what things are, but not how to use an
/// app, nor this week's news.
pub async fn search(
    question: &str,
    google_key: Option<String>,
    encyclopedia: bool,
) -> Option<Found> {
    let look = async {
        let client = reqwest::Client::builder()
            .https_only(true)
            .user_agent("Mozilla/5.0 (compatible; Jack desktop assistant)")
            .timeout(PATIENCE)
            .build()
            .ok()?;
        if let Some(key) = google_key {
            if let Some(found) = google(&client, question, &key).await {
                return Some(found);
            }
        }
        match duckduckgo(&client, question).await {
            Some(found) => Some(found),
            None if encyclopedia => wikipedia(&client, question).await,
            None => None,
        }
    };
    tokio::time::timeout(PATIENCE * 3, look).await.ok()?
}

/// Gemini searches Google itself and sums up what it found.
async fn google(client: &reqwest::Client, question: &str, key: &str) -> Option<Found> {
    let body = serde_json::json!({
        "contents": [{ "parts": [{ "text": format!(
            "Search the web, then give the facts or exact steps that settle this, in at most \
             150 words: {question}"
        ) }] }],
        "tools": [{ "google_search": {} }]
    });
    let request = client
        .post(GOOGLE)
        .header("x-goog-api-key", key)
        .json(&body);
    let reply = request
        .timeout(PATIENCE * 2)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    read_google(&reply.json().await.ok()?)
}

fn read_google(reply: &serde_json::Value) -> Option<Found> {
    let answer = &reply["candidates"][0];
    let parts = answer["content"]["parts"].as_array()?;
    let notes: String = parts.iter().filter_map(|p| p["text"].as_str()).collect();
    let chunks = answer["groundingMetadata"]["groundingChunks"].as_array();
    let names = chunks
        .into_iter()
        .flatten()
        .filter_map(|c| c["web"]["title"].as_str());
    let mut sources: Vec<String> = Vec::new();
    for name in names {
        if sources.len() < 3 && !sources.iter().any(|s| s == name) {
            sources.push(name.to_string());
        }
    }
    (!notes.trim().is_empty()).then_some(Found { notes, sources })
}

async fn wikipedia(client: &reqwest::Client, question: &str) -> Option<Found> {
    let mut address = Url::parse("https://en.wikipedia.org/w/api.php").ok()?;
    address.query_pairs_mut().extend_pairs([
        ("action", "query"),
        ("format", "json"),
        ("generator", "search"),
        ("gsrlimit", "3"),
        ("prop", "extracts"),
        ("exintro", "1"),
        ("explaintext", "1"),
        ("exsentences", "5"),
        ("gsrsearch", question),
    ]);
    let reply: serde_json::Value = client.get(address).send().await.ok()?.json().await.ok()?;
    let pages = reply["query"]["pages"].as_object()?;
    let mut pages: Vec<_> = pages.values().collect();
    pages.sort_by_key(|p| p["index"].as_i64());
    let lines = pages.iter().filter_map(|p| {
        Some(format!(
            "- {}: {}\n",
            p["title"].as_str()?,
            p["extract"].as_str()?
        ))
    });
    let notes: String = lines.collect();
    (!notes.is_empty()).then(|| Found {
        notes,
        sources: vec!["wikipedia.org".into()],
    })
}

async fn duckduckgo(client: &reqwest::Client, question: &str) -> Option<Found> {
    if REFUSED.lock().unwrap().is_some_and(|t| t.elapsed() < REST) {
        return None;
    }
    let mut address = Url::parse("https://lite.duckduckgo.com/lite/").ok()?;
    address.query_pairs_mut().append_pair("q", question);
    let reply = client.get(address).send().await.ok()?;
    // Anything but a plain "OK" means it wants a person, not a program.
    if reply.status() != reqwest::StatusCode::OK {
        *REFUSED.lock().unwrap() = Some(Instant::now());
        return None;
    }
    let page = reply.text().await.ok()?;
    let hits = read_results(&page);
    if hits.is_empty() {
        return None;
    }
    // The summaries often do. Two whole pages add the exact steps, read side by side.
    let readable = hits.iter().filter(|h| !is_video(&h.address)).take(2);
    let pages = futures_util::future::join_all(
        readable.map(|h| tokio::time::timeout(PATIENCE, read_page(client, h, question))),
    )
    .await;
    let mut notes = String::new();
    for h in hits.iter().take(5) {
        notes += &format!("- {}: {}\n", h.title, h.words);
    }
    for passage in pages.into_iter().flatten().flatten() {
        notes += &format!("- From a page: {passage}\n");
    }
    let mut sources: Vec<String> = Vec::new();
    for host in hits.iter().take(3).filter_map(|h| h.address.host_str()) {
        let host = host.trim_start_matches("www.").to_string();
        if !sources.contains(&host) {
            sources.push(host);
        }
    }
    Some(Found { notes, sources })
}

fn is_video(address: &Url) -> bool {
    address
        .host_str()
        .is_some_and(|h| h.ends_with("youtube.com") || h.ends_with("vimeo.com"))
}

/// The most useful sentences of a page, up to about 1,200 letters.
async fn read_page(client: &reqwest::Client, hit: &Hit, question: &str) -> Option<String> {
    let mut reply = client
        .get(hit.address.clone())
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    let mut bytes = Vec::new();
    while let Some(part) = reply.chunk().await.ok()? {
        bytes.extend_from_slice(&part);
        if bytes.len() > MOST_PAGE {
            break;
        }
    }
    let text = plain(&without_code(&String::from_utf8_lossy(&bytes)));
    let useful = best_sentences(&text, question);
    (!useful.is_empty()).then_some(useful)
}

fn best_sentences(text: &str, question: &str) -> String {
    const DOING: [&str; 10] = [
        "click", "select", "drag", "menu", "press", "open", "choose", "panel", "tab", "button",
    ];
    let question = question.to_lowercase();
    let wanted: Vec<&str> = question
        .split_whitespace()
        .filter(|w| w.len() > 3)
        .collect();
    let sentences: Vec<&str> = text
        .split_inclusive(['.', '!', '?'])
        .map(str::trim)
        .filter(|s| (30..400).contains(&s.len()))
        .collect();
    let score = |s: &str| {
        let s = s.to_lowercase();
        2 * wanted.iter().filter(|w| s.contains(**w)).count()
            + DOING.iter().filter(|w| s.contains(**w)).count()
    };
    let mut best: Vec<(usize, usize)> = sentences
        .iter()
        .enumerate()
        .map(|(i, s)| (score(s), i))
        .filter(|(n, _)| *n > 2)
        .collect();
    best.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut chosen: Vec<usize> = best.into_iter().take(9).map(|(_, i)| i).collect();
    chosen.sort_unstable(); // back in reading order, because steps have an order
    let mut out = String::new();
    for i in chosen {
        if out.len() + sentences[i].len() > 1200 {
            break;
        }
        out += sentences[i];
        out.push(' ');
    }
    out.trim().to_string()
}

fn read_results(page: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    for block in page.split("rel=\"nofollow\" href=\"").skip(1) {
        let Some((link, rest)) = block.split_once('"') else {
            continue;
        };
        let Some(title) = between(rest, "class='result-link'>", "</a>") else {
            continue;
        };
        let words = between(rest, "class='result-snippet'>", "</td>").unwrap_or_default();
        // Links go through DuckDuckGo first; the real address is inside.
        let link = format!("https:{}", link.replace("&amp;", "&"));
        let Ok(link) = Url::parse(&link) else {
            continue;
        };
        let Some(real) = link.query_pairs().find(|(k, _)| k == "uddg") else {
            continue;
        };
        if let Ok(address) = Url::parse(&real.1) {
            let public =
                address.scheme() == "https" && address.domain().is_some_and(|d| d.contains('.'));
            if public && !address.path().ends_with("y.js") {
                hits.push(Hit {
                    title: plain(title),
                    words: plain(words),
                    address,
                });
            }
        }
    }
    hits
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let from = text.find(start)? + start.len();
    Some(&text[from..from + text[from..].find(end)?])
}

/// Removes the parts of a page nobody reads: scripts and styling.
fn without_code(page: &str) -> String {
    let mut page = page.to_string();
    for tag in ["script", "style", "noscript", "svg"] {
        let mut out = String::with_capacity(page.len());
        let mut rest = page.as_str();
        while let Some(start) = rest.find(&format!("<{tag}")) {
            out += &rest[..start];
            let close = format!("</{tag}>");
            rest = rest[start..]
                .find(&close)
                .map_or("", |e| &rest[start + e + close.len()..]);
        }
        out += rest;
        page = out;
    }
    page
}

/// Text without tags, with ordinary spaces.
fn plain(html: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in html.chars() {
        match c {
            '<' => {
                inside = true;
                out.push(' ');
            }
            '>' => inside = false,
            c if !inside => out.push(c),
            _ => {}
        }
    }
    let out = out
        .replace("&amp;", "&")
        .replace("&#x27;", "'")
        .replace("&#39;", "'")
        .replace("&quot;", "\"")
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">");
    out.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(" .", ".")
        .replace(" ,", ",")
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<a rel="nofollow" href="//duckduckgo.com/l/?uddg=https%3A%2F%2Fwww.example.com%2Fhow&amp;rut=1" class='result-link'>How to <b>add</b> titles</a>
        <td class='result-snippet'>Open <b>Titles</b> &amp; drag.</td>
        <a rel="nofollow" href="//duckduckgo.com/l/?uddg=http%3A%2F%2F127.0.0.1%2Fadmin&amp;rut=2" class='result-link'>Local</a><td class='result-snippet'>x</td>"#;

    #[test]
    fn results_are_read_and_unsafe_addresses_dropped() {
        let hits = read_results(PAGE);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "How to add titles");
        assert_eq!(hits[0].words, "Open Titles & drag.");
        assert_eq!(hits[0].address.as_str(), "https://www.example.com/how");
        assert!(read_results("<html>nothing</html>").is_empty());
    }

    #[test]
    fn useful_sentences_keep_their_order() {
        let text = "Our newsletter is great and you should join it now. First open the Titles panel in the toolbar. \
                    We love cats and dogs and birds here. Then drag the title onto the timeline and select it.";
        let got = best_sentences(text, "add title timeline");
        assert_eq!(got, "First open the Titles panel in the toolbar. Then drag the title onto the timeline and select it.");
    }

    #[test]
    fn code_is_removed_even_if_broken() {
        assert_eq!(
            plain(&without_code("a<script>evil()</script>b<style>x")),
            "ab"
        );
    }

    #[test]
    fn googles_answer_and_sources_are_read() {
        let reply = serde_json::json!({ "candidates": [{
            "content": { "parts": [{ "text": "Open Titles, " }, { "text": "then drag." }] },
            "groundingMetadata": { "groundingChunks": [
                { "web": { "title": "example.com" } }, { "web": { "title": "example.com" } }
            ] }
        }] });
        let found = read_google(&reply).unwrap();
        assert_eq!(
            (found.notes.as_str(), found.sources),
            ("Open Titles, then drag.", vec!["example.com".to_string()])
        );
        assert!(read_google(&serde_json::json!({ "error": {} })).is_none());
    }

    /// Uses the internet. Run with: cargo test real_search -- --ignored --nocapture
    #[test]
    #[ignore]
    fn real_search() {
        let began = std::time::Instant::now();
        let found =
            tauri::async_runtime::block_on(search("Blender software latest version", None, true))
                .unwrap();
        println!(
            "{} ms, from {:?}\n{}",
            began.elapsed().as_millis(),
            found.sources,
            found.notes
        );
    }
}
