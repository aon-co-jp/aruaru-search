use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    io::{self, Read, Write},
    process::Command,
};

const QUERY:&str = "query($q:String!){search(type:REPOSITORY,query:$q,first:10){repositoryCount nodes{... on Repository{isPrivate nameWithOwner url description stargazerCount primaryLanguage{name}}}} rateLimit{remaining resetAt}}";

fn parse(bytes: &[u8]) -> io::Result<Value> {
    let s = std::str::from_utf8(bytes).map_err(io::Error::other)?;
    rjson::secure::parse_secure(s, &rjson::secure::Limits::default())
        .map_err(|_| io::Error::other("invalid research JSON"))
}

fn analyze(v: Value, github: bool) -> io::Result<Value> {
    if v.get("errors").is_some() || v.get("error").is_some() {
        return Err(io::Error::other(
            "provider error; check quota and authorization",
        ));
    }
    let mut groups = BTreeMap::new();
    let mut hits = Vec::new();
    let rows = if github {
        &v["data"]["search"]["nodes"]
    } else {
        &v["items"]
    };
    let empty = vec![];
    let rows = match rows.as_array() {
        Some(a) => a,
        None if !github && v["searchInformation"]["totalResults"] == "0" => &empty,
        _ => return Err(io::Error::other("missing search results")),
    };
    for r in rows.iter().take(10) {
        if github {
            if r["isPrivate"] != false {
                continue;
            }
            *groups
                .entry(
                    r["primaryLanguage"]["name"]
                        .as_str()
                        .unwrap_or("unknown")
                        .to_owned(),
                )
                .or_insert(0) += 1;
            hits.push(r.clone());
        } else if let Some(url) = r["link"].as_str().and_then(|s| reqwest::Url::parse(s).ok()) {
            if !matches!(url.scheme(), "http" | "https") {
                continue;
            }
            if let Some(host) = url.host_str() {
                *groups.entry(host.to_owned()).or_insert(0) += 1;
                hits.push(json!({"url":url.as_str(),"title":r["title"],"snippet":r["snippet"]}));
            }
        }
    }
    Ok(
        json!({"sampleSize":hits.len(),"results":hits,"groups":groups,"groupBy":if github{"language"}else{"domain"},"rateLimit":v["data"]["rateLimit"]}),
    )
}

fn links(q: &str) -> Value {
    let make = |base: &str| {
        let mut u = reqwest::Url::parse(base).unwrap();
        u.query_pairs_mut().append_pair("q", q);
        u.to_string()
    };
    json!({"google":make("https://www.google.com/search"),"github":make("https://github.com/search?type=repositories")})
}

pub fn run() -> io::Result<()> {
    let args: Vec<_> = std::env::args().skip(2).collect();
    let report = match args.as_slice() {
        [] => {
            json!({"local":"Free, no per-query quota. Up to 100 results, 2 MiB text per file. Use local without --llm.","web":"Service limits and provider restrictions apply.","links QUERY":"Manual Google and GitHub search; provider terms apply.","github QUERY":"Authenticated gh GraphQL, subject to quota; first 10 public repositories grouped by language.","google-file PATH":"Offline Custom Search JSON analysis by domain, first 10 items."})
        }
        [mode, q] if mode == "links" && !q.trim().is_empty() => links(q),
        [mode, q] if mode == "github" && !q.trim().is_empty() => {
            let out = Command::new("gh")
                .args([
                    "api",
                    "graphql",
                    "--hostname",
                    "github.com",
                    "-f",
                    &format!("query={QUERY}"),
                    "-f",
                    &format!("q={q} is:public"),
                ])
                .output()?;
            if !out.status.success() {
                return Err(io::Error::other(
                    "GitHub request failed; check gh authentication, query and rate limits",
                ));
            }
            analyze(parse(&out.stdout)?, true)?
        }
        [mode, path] if mode == "google-file" => {
            let mut buf = Vec::new();
            std::fs::File::open(path)?
                .take(2097153)
                .read_to_end(&mut buf)?;
            if buf.len() > 2097152 {
                return Err(io::Error::other("file exceeds 2 MiB"));
            }
            analyze(parse(&buf)?, false)?
        }
        _ => {
            return Err(io::Error::other(
                "research [links QUERY | github QUERY | google-file PATH]",
            ))
        }
    };
    let mut stdout = io::stdout().lock();
    stdout.write_all(
        &rjson::fast::to_vec(&report).map_err(|_| io::Error::other("JSON encoding failed"))?,
    )?;
    writeln!(stdout)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sources() {
        assert_eq!(
            links("a &b")["google"],
            "https://www.google.com/search?q=a+%26b"
        );
        let g=analyze(json!({"items":[{"link":"https://example.org/x"},{"link":"javascript:x"},{"link":"https://example.org/y"}]}),false).unwrap();
        assert_eq!(g["groups"]["example.org"], 2);
        assert!(analyze(json!({"errors":[]}), true).is_err());
        assert!(parse(br#"{"a":1,"a":2}"#).is_err());
    }
    #[test]
    fn public_only() {
        let g=analyze(json!({"data":{"search":{"nodes":[{"isPrivate":true},{"isPrivate":false,"primaryLanguage":{"name":"Rust"}},null]}}}),true).unwrap();
        assert_eq!(g["sampleSize"], 1);
        assert_eq!(g["groups"]["Rust"], 1);
    }
}
