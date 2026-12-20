use crate::{MODEL, Result};
use serde_json::{Value, json};
use std::time::Duration;

pub const DIGEST: &str = "92a443adb124f5e805bbdee23fdb38fcd22a7bf00a1016b53f764e741369c600";

#[derive(Clone, PartialEq, Debug)]
pub struct Pin {
    pub name: String,
    pub digest: String,
}
impl Default for Pin {
    fn default() -> Self {
        Self {
            name: MODEL.into(),
            digest: DIGEST.into(),
        }
    }
}
impl Pin {
    pub fn value(&self) -> Value {
        json!({"name":self.name,"digest":self.digest})
    }
}

fn local(row: &Value) -> Option<Pin> {
    let name = row["name"].as_str()?;
    let digest = row["digest"].as_str()?;
    if name.is_empty()
        || name.len() > 200
        || !name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-/:".contains(&c))
        || name.contains("..")
        || name.to_ascii_lowercase().contains("cloud")
        || digest.len() != 64
        || !digest.bytes().all(|c| c.is_ascii_hexdigit())
        || !row["remote_model"].is_null()
        || !row["remote_host"].is_null()
        || row["size"].as_u64()? == 0
        || row["details"]["format"] != "gguf"
    {
        return None;
    }
    Some(Pin {
        name: name.into(),
        digest: digest.into(),
    })
}

pub fn client() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .build()?)
}

async fn metadata(request: reqwest::RequestBuilder) -> Result<Value> {
    let mut response = request
        .timeout(Duration::from_secs(4))
        .send()
        .await?
        .error_for_status()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        if bytes.len() + chunk.len() > 1048576 {
            return Err("metadata".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(serde_json::from_slice(&bytes)?)
}

pub async fn inventory(client: &reqwest::Client) -> Result<Vec<Pin>> {
    let data = metadata(client.get("http://127.0.0.1:11434/api/tags")).await?;
    Ok(data["models"]
        .as_array()
        .ok_or("model list")?
        .iter()
        .filter_map(local)
        .take(128)
        .collect())
}

pub async fn verify(client: &reqwest::Client, pin: &Pin) -> Result<()> {
    if !inventory(client).await?.contains(pin) {
        return Err("missing model".into());
    }
    let data = metadata(
        client
            .post("http://127.0.0.1:11434/api/show")
            .json(&json!({"model":pin.name})),
    )
    .await?;
    if !data["remote_model"].is_null()
        || !data["remote_host"].is_null()
        || !data["capabilities"]
            .as_array()
            .is_some_and(|c| c.iter().any(|v| v == "completion"))
    {
        return Err("unavailable chat model".into());
    }
    Ok(())
}

#[test]
fn reject_remote_and_malformed_tags() {
    let row = json!({"name":"second:latest","digest":"a".repeat(64),"size":10,"details":{"format":"gguf"}});
    assert!(local(&row).is_some());
    for (key, value) in [
        ("remote_host", json!("https://example.invalid")),
        ("remote_model", json!("remote")),
        ("digest", json!("bad")),
        ("name", json!("test:cloud")),
        ("size", json!(0)),
    ] {
        let mut bad = row.clone();
        bad[key] = value;
        assert!(local(&bad).is_none());
    }
}

// Read the cached catalogue only. It is not evidence of an active subscription.
pub fn catalog() -> Option<Value> {
    use std::{io::Read, path::PathBuf};
    let path = PathBuf::from(std::env::var_os("USERPROFILE")?).join(".pi/agent/models-store.json");
    let mut bytes = Vec::new();
    std::fs::File::open(&path)
        .ok()?
        .take(2_097_153)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() > 2_097_152 {
        return None;
    }
    let data: Value = serde_json::from_slice(&bytes).ok()?;
    let ids = copilot_ids(&path.with_file_name("auth.json")).unwrap_or_default();
    Some(catalog_names(&data, &ids))
}

fn copilot_ids(path: &std::path::Path) -> Option<Vec<String>> {
    use std::io::Read;
    #[derive(serde::Deserialize)]
    struct Profile {
        #[serde(rename = "github-copilot")]
        copilot: Account,
    }
    #[derive(serde::Deserialize)]
    struct Account {
        #[serde(rename = "availableModelIds")]
        ids: Vec<String>,
    }
    let mut bytes = zeroize::Zeroizing::new(Vec::new());
    std::fs::File::open(path)
        .ok()?
        .take(1_048_577)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() > 1_048_576 {
        return None;
    }
    Some(serde_json::from_slice::<Profile>(&bytes).ok()?.copilot.ids)
}

fn catalog_names(data: &Value, ids: &[String]) -> Value {
    let mut result = json!({});
    for provider in ["openai-codex", "github-copilot"] {
        if let Some(rows) = data[provider]["models"].as_array() {
            let names: Vec<_> = rows
                .iter()
                .filter_map(|row| row["id"].as_str())
                .filter(|id| provider != "github-copilot" || ids.iter().any(|item| item == *id))
                .filter(|id| {
                    !id.is_empty()
                        && id.len() <= 128
                        && id
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"._-/:".contains(&b))
                })
                .take(256)
                .collect();
            if !names.is_empty() {
                result[provider] = json!(names)
            }
        }
    }
    result
}

#[test]
fn catalog_only_returns_names() {
    let data = json!({"openai":{"models":[{"id":"api"}]},"openai-codex":{"models":[{"id":"demo","extra":"discard"},{"id":"bad id"}]},"github-copilot":{"models":[{"id":"ok"},{"id":"unavailable"}]}});
    assert_eq!(catalog_names(&data, &[]), json!({"openai-codex":["demo"]}));
    assert_eq!(
        catalog_names(&data, &["ok".into()]),
        json!({"openai-codex":["demo"],"github-copilot":["ok"]})
    );
}
