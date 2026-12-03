use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

pub const MAX_NODES: usize = 50;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Graph {
    pub version: u32,
    pub nodes: Vec<Node>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(flatten)]
    pub kind: NodeKind,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum NodeKind {
    HttpRequest {
        method: HttpMethod,
        url: String,
        #[serde(default)]
        headers: BTreeMap<String, String>,
        #[serde(default)]
        body: Option<String>,
    },
    Delay {
        amount: u32,
        unit: DelayUnit,
    },
    Approval {
        message: String,
        #[serde(default)]
        notify_url: Option<String>,
        #[serde(default)]
        timeout_hours: Option<u32>,
    },
    WaitWebhook {
        #[serde(default)]
        notify_url: Option<String>,
        #[serde(default)]
        timeout_hours: Option<u32>,
    },
    Condition {
        left: String,
        op: Op,
        #[serde(default)]
        right: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DelayUnit {
    Seconds,
    Minutes,
    Hours,
    Days,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    Eq,
    Ne,
    Gt,
    Lt,
    Contains,
    Exists,
}

impl Graph {
    pub fn empty() -> Self {
        Graph {
            version: 1,
            nodes: Vec::new(),
        }
    }

    pub fn empty_json() -> String {
        serde_json::to_string(&Graph::empty()).expect("empty graph serializes")
    }

    pub fn parse(json: &str) -> Result<Graph, String> {
        serde_json::from_str(json).map_err(|error| format!("invalid flow graph: {error}"))
    }

    /// Rules: <= 50 nodes, ids are [A-Za-z0-9_-] and unique (ids become durable step names),
    /// URLs are http(s) with a literal public host, delays > 0.
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 {
            return Err("unsupported graph version".into());
        }
        if self.nodes.len() > MAX_NODES {
            return Err(format!("a flow can have at most {MAX_NODES} steps"));
        }
        let mut seen = HashSet::new();
        for node in &self.nodes {
            let valid_id = !node.id.is_empty()
                && node.id.len() <= 40
                && node
                    .id
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
            if !valid_id {
                return Err(format!("invalid step id `{}`", node.id));
            }
            if !seen.insert(node.id.as_str()) {
                return Err(format!("duplicate step id `{}`", node.id));
            }
            match &node.kind {
                NodeKind::HttpRequest { url, .. } => check_url(url)?,
                NodeKind::Approval {
                    notify_url: Some(url),
                    ..
                }
                | NodeKind::WaitWebhook {
                    notify_url: Some(url),
                    ..
                } => check_url(url)?,
                NodeKind::Delay { amount, .. } if *amount == 0 => {
                    return Err(format!("step `{}`: delay must be greater than 0", node.id));
                }
                _ => {}
            }
        }
        Ok(())
    }
}

/// Block non-http(s) schemes, templated hosts, and literal private/loopback hosts (basic SSRF guard).
fn check_url(url: &str) -> Result<(), String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .ok_or_else(|| format!("url must start with http:// or https://: {url}"))?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains("{{") {
        return Err("the host of a url cannot be empty or templated".into());
    }
    let host = authority.rsplit('@').next().unwrap_or(authority);
    let host = host.split(':').next().unwrap_or(host).to_ascii_lowercase();
    let private = host == "localhost"
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host.starts_with("127.")
        || host.starts_with("10.")
        || host.starts_with("192.168.")
        || host.starts_with("169.254.")
        || host == "0.0.0.0"
        || host == "[::1]"
        || (host.starts_with("172.")
            && host
                .split('.')
                .nth(1)
                .and_then(|n| n.parse::<u8>().ok())
                .is_some_and(|n| (16..=31).contains(&n)));
    if private {
        return Err(format!("private or local hosts are not allowed: {host}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(json: &str) -> Graph {
        Graph::parse(json).unwrap()
    }

    #[test]
    fn parses_all_five_node_types() {
        let graph = parse(
            r#"{"version":1,"nodes":[
            {"id":"a","type":"http_request","method":"POST","url":"https://example.com/x","body":"{}"},
            {"id":"b","type":"delay","amount":5,"unit":"minutes"},
            {"id":"c","type":"approval","message":"ok?","timeout_hours":72},
            {"id":"d","type":"wait_webhook"},
            {"id":"e","type":"condition","left":"1","op":"eq","right":"1"}]}"#,
        );
        assert_eq!(graph.nodes.len(), 5);
        assert!(graph.validate().is_ok());
    }

    #[test]
    fn rejects_duplicate_ids() {
        let graph = parse(
            r#"{"version":1,"nodes":[
            {"id":"a","type":"delay","amount":1,"unit":"hours"},
            {"id":"a","type":"delay","amount":1,"unit":"hours"}]}"#,
        );
        assert!(graph.validate().unwrap_err().contains("duplicate"));
    }

    #[test]
    fn rejects_private_hosts_and_bad_schemes() {
        for url in [
            "http://localhost/x",
            "http://127.0.0.1/x",
            "http://10.0.0.5/x",
            "http://172.20.1.1/x",
            "http://169.254.169.254/latest",
            "ftp://example.com",
            "https://{{trigger.host}}/x",
        ] {
            let json = format!(
                r#"{{"version":1,"nodes":[{{"id":"a","type":"http_request","method":"GET","url":"{url}"}}]}}"#
            );
            assert!(parse(&json).validate().is_err(), "{url} should be rejected");
        }
    }

    #[test]
    fn rejects_bad_ids_and_zero_delay() {
        assert!(
            parse(r#"{"version":1,"nodes":[{"id":"a b","type":"delay","amount":1,"unit":"hours"}]}"#)
                .validate()
                .is_err()
        );
        assert!(
            parse(r#"{"version":1,"nodes":[{"id":"a","type":"delay","amount":0,"unit":"hours"}]}"#)
                .validate()
                .is_err()
        );
    }
}
