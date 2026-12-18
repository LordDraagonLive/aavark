//! Encrypted per-Galaxy revisions. Plaintext search runs inside the local core.
use crate::{Result, storage::Database};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{Postgres, Transaction};

type Row = (i64, String, i32, Vec<u8>, String);
fn field<'a>(v: &'a Value, key: &str, limit: usize) -> Result<&'a str> {
    v[key]
        .as_str()
        .filter(|s| !s.trim().is_empty() && s.len() <= limit && !s.contains('\0'))
        .ok_or("invalid field".into())
}

impl Database {
    fn decode_item(
        &self,
        g: &str,
        kind: &str,
        (seq, id, version, bytes, date): Row,
    ) -> Result<Value> {
        let text = self.open(g, &id, &format!("library/{kind}/{version}"), &bytes)?;
        let mut item: Value = serde_json::from_str(&text)?;
        item["id"] = json!(id);
        item["version"] = json!(version);
        item["seq"] = json!(seq);
        item["date"] = json!(date);
        Ok(item)
    }

    async fn page(
        &self,
        g: &str,
        kind: &str,
        only: &str,
        mut before: i64,
        query: &str,
    ) -> Result<Value> {
        let mut tx = self.scoped(g).await?;
        let mut items = vec![];
        let search = query.trim().to_lowercase();
        loop {
            // Apply the cursor after excluding superseded revisions. History explicitly supplies an id.
            let rows: Vec<Row> = sqlx::query_as(
                "SELECT seq,id,version,payload,saved::text FROM library a
              WHERE owner=$1 AND galaxy=$2 AND kind=$3 AND seq<$4
                AND (($5<>'' AND id=$5) OR ($5='' AND NOT EXISTS(
                  SELECT 1 FROM library b WHERE b.owner=$1 AND b.galaxy=$2 AND b.kind=$3
                  AND b.id=a.id AND b.version>a.version)))
              ORDER BY seq DESC LIMIT 16",
            )
            .bind(&self.owner)
            .bind(g)
            .bind(kind)
            .bind(before)
            .bind(only)
            .fetch_all(&mut *tx)
            .await?;
            let last = rows.len() < 16;
            for row in rows {
                before = row.0;
                let item = self.decode_item(g, kind, row)?;
                if search.is_empty()
                    || ["text", "source"].iter().any(|k| {
                        item[*k]
                            .as_str()
                            .unwrap_or("")
                            .to_lowercase()
                            .contains(&search)
                    })
                {
                    items.push(item);
                    if items.len() == 16 {
                        tx.commit().await?;
                        return Ok(json!({"items":items,"before":before}));
                    }
                }
            }
            if last {
                break;
            }
        }
        tx.commit().await?;
        Ok(json!({"items":items}))
    }

    async fn write_item(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        g: &str,
        kind: &str,
        id: &str,
        version: i32,
        data: Value,
    ) -> Result<bool> {
        let bytes = self.seal(
            g,
            id,
            &format!("library/{kind}/{version}"),
            &data.to_string(),
        )?;
        let result = sqlx::query(
            "INSERT INTO library(owner,galaxy,kind,id,version,payload)
            VALUES($1,$2,$3,$4,$5,$6) ON CONFLICT DO NOTHING",
        )
        .bind(&self.owner)
        .bind(g)
        .bind(kind)
        .bind(id)
        .bind(version)
        .bind(bytes)
        .execute(&mut **tx)
        .await?;
        Ok(result.rows_affected() == 1)
    }

    pub async fn library(&self, g: &str, c: &Value) -> Result<Value> {
        let kind = field(c, "kind", 10)?;
        if !matches!(kind, "memory" | "archive") {
            return Err("kind".into());
        }
        let action = field(c, "action", 16)?;
        if action == "list" || action == "versions" {
            let only = if action == "versions" {
                field(c, "id", 64)?
            } else {
                ""
            };
            let query = c["query"].as_str().unwrap_or("");
            if query.len() > 512 {
                return Err("query".into());
            }
            return self
                .page(
                    g,
                    kind,
                    only,
                    c["before"].as_i64().unwrap_or(i64::MAX),
                    query,
                )
                .await;
        }
        let mut tx = self.scoped(g).await?;
        let result = match (kind, action) {
            ("memory", "save") => {
                let id = field(c, "id", 32)?;
                if id.len() != 32 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err("id".into());
                }
                let expected = i32::try_from(c["version"].as_u64().ok_or("revision")?)?;
                let text = field(c, "text", 4096)?.trim();
                let row: Option<Row> = sqlx::query_as(
                    "SELECT seq,id,version,payload,saved::text FROM library
                  WHERE owner=$1 AND galaxy=$2 AND kind=$3 AND id=$4 ORDER BY version DESC LIMIT 1",
                )
                .bind(&self.owner)
                .bind(g)
                .bind(kind)
                .bind(id)
                .fetch_optional(&mut *tx)
                .await?;
                let old = row.map(|r| self.decode_item(g, kind, r)).transpose()?;
                let current = old
                    .as_ref()
                    .map_or(0, |v| v["version"].as_i64().unwrap_or(0));
                let data = if let Some(v) = &old {
                    if v["text"] == text
                        && (current == expected as i64 || current == expected as i64 + 1)
                    {
                        return Ok(json!({"saved":true,"version":current}));
                    }
                    json!({"text":text,"source":v["source"],"origin":v["origin"]})
                } else if let Some(origin) = c["origin"].as_str() {
                    let source: Row = sqlx::query_as(
                        "SELECT seq,id,version,payload,saved::text FROM library
                      WHERE owner=$1 AND galaxy=$2 AND kind='archive' AND id=$3 AND version=1",
                    )
                    .bind(&self.owner)
                    .bind(g)
                    .bind(origin)
                    .fetch_one(&mut *tx)
                    .await?;
                    let source = self.decode_item(g, "archive", source)?;
                    json!({"text":text,"source":source["source"],"origin":origin})
                } else {
                    json!({"text":text,"source":"Manual"})
                };
                if current != expected as i64
                    || !self
                        .write_item(
                            &mut tx,
                            g,
                            kind,
                            id,
                            expected.checked_add(1).ok_or("version")?,
                            data,
                        )
                        .await?
                {
                    return Ok(json!({"error":"Revision changed. Reload before editing."}));
                }
                json!({"saved":true,"version":expected+1})
            }
            ("archive", "import") => {
                let rows = c["items"].as_array().ok_or("items")?;
                if rows.is_empty() || rows.len() > 200 {
                    return Err("selection".into());
                }
                let mut added = 0;
                for row in rows {
                    let conversation = field(row, "conversation", 256)?;
                    let message = field(row, "message", 256)?;
                    let role = field(row, "role", 10)?;
                    let title = field(row, "title", 1024)?;
                    let text = field(row, "text", 65536)?;
                    if !matches!(role, "assistant" | "user") {
                        return Err("role".into());
                    }
                    let key = json!([&self.owner, g, conversation, message, role, text]);
                    let id = format!("{:x}", Sha256::digest(key.to_string()));
                    let data = json!({"source":format!("ChatGPT / {title} / {role}"),"text":text,
                        "conversation":conversation,"message":message,"role":role,"created":row["created"].as_f64()});
                    if data.to_string().len() > 131072 {
                        return Err("limit".into());
                    }
                    if self.write_item(&mut tx, g, kind, &id, 1, data).await? {
                        added += 1
                    }
                }
                json!({"added":added,"duplicates":rows.len()-added})
            }
            _ => return Err("action".into()),
        };
        tx.commit().await?;
        Ok(result)
    }
}
