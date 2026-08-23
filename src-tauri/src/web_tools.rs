use crate::types::{WebScanRequest, WebScanResult};
use quick_xml::Reader;
use quick_xml::events::Event;
use reqwest::{Client, Response, StatusCode};
use scraper::{Html, Selector};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::time::Duration;
use url::Url;

fn is_private_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_broadcast()
                || ip.is_documentation()
                || ip.is_unspecified()
                || ip.octets()[0] == 0
        }
        IpAddr::V6(ip) => {
            ip.is_loopback()
                || ip.is_unspecified()
                || ip.is_unique_local()
                || ip.is_unicast_link_local()
                || is_ipv4_mapped_private(ip)
        }
    }
}

fn is_ipv4_mapped_private(ip: Ipv6Addr) -> bool {
    ip.to_ipv4_mapped()
        .map(|v: Ipv4Addr| is_private_ip(IpAddr::V4(v)))
        .unwrap_or(false)
}

pub(crate) async fn validate_public_url(url: &Url) -> Result<(), String> {
    if !matches!(url.scheme(), "http" | "https") {
        return Err("Only http:// and https:// URLs are allowed".into());
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("URLs containing credentials are not allowed".into());
    }
    let host = url.host_str().ok_or("URL has no hostname")?;
    if host.eq_ignore_ascii_case("localhost") || host.ends_with(".localhost") {
        return Err("Local and private network addresses are blocked".into());
    }
    let port = url.port_or_known_default().ok_or("URL has no valid port")?;
    let resolved: Vec<_> = tokio::net::lookup_host((host, port))
        .await
        .map_err(|e| format!("Unable to resolve hostname: {e}"))?
        .collect();
    if resolved.is_empty() {
        return Err("Hostname did not resolve".into());
    }
    if resolved.iter().any(|addr| is_private_ip(addr.ip())) {
        return Err("Local, link-local and private network addresses are blocked".into());
    }
    Ok(())
}

fn client() -> Result<Client, String> {
    Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(12))
        .connect_timeout(Duration::from_secs(6))
        .user_agent("Pixel-Media-Toolbox/1.1 (+local website audit)")
        .build()
        .map_err(|e| e.to_string())
}

async fn safe_get(client: &Client, mut url: Url) -> Result<(Url, Response, usize), String> {
    for redirects in 0..=5 {
        validate_public_url(&url).await?;
        let response = client
            .get(url.clone())
            .header(
                "Accept",
                "text/html,application/xml,text/xml;q=0.9,*/*;q=0.5",
            )
            .send()
            .await
            .map_err(|e| format!("Request failed: {e}"))?;
        if response
            .remote_addr()
            .map(|a| is_private_ip(a.ip()))
            .unwrap_or(false)
        {
            return Err("The server resolved to a private or local network address".into());
        }
        if response.status().is_redirection() {
            if redirects == 5 {
                return Err("Redirect limit exceeded".into());
            }
            let location = response
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|v| v.to_str().ok())
                .ok_or("Redirect response has no valid Location header")?;
            url = url
                .join(location)
                .map_err(|e| format!("Invalid redirect URL: {e}"))?;
            continue;
        }
        return Ok((url, response, redirects));
    }
    Err("Redirect limit exceeded".into())
}

fn status_kind(status: StatusCode) -> &'static str {
    if status.is_success() {
        "OK"
    } else if status.is_redirection() {
        "REDIRECT"
    } else if status == StatusCode::REQUEST_TIMEOUT {
        "TIMEOUT"
    } else {
        "BROKEN"
    }
}

async fn alt_scan(client: &Client, source: Url) -> Result<WebScanResult, String> {
    let (final_url, response, _) = safe_get(client, source.clone()).await?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("Page returned HTTP {status}"));
    }
    let body = response
        .text()
        .await
        .map_err(|e| format!("Unable to read page: {e}"))?;
    if body.len() > 5_000_000 {
        return Err("Page is larger than the 5 MB audit limit".into());
    }
    let document = Html::parse_document(&body);
    let selector = Selector::parse("img").map_err(|e| e.to_string())?;
    let mut rows = Vec::new();
    let mut missing = 0;
    let mut empty = 0;
    let mut existing = 0;
    for image in document.select(&selector).take(1000) {
        let src = image.value().attr("src").unwrap_or("");
        let alt = image.value().attr("alt");
        let state = match alt {
            None => {
                missing += 1;
                "Missing ALT"
            }
            Some(v) if v.trim().is_empty() => {
                empty += 1;
                "Empty ALT"
            }
            Some(_) => {
                existing += 1;
                "Existing ALT"
            }
        };
        rows.push(json!({"image": src, "alt": alt.unwrap_or(""), "status": state}));
    }
    Ok(WebScanResult {
        kind: "alt".into(),
        source_url: final_url.to_string(),
        summary: json!({"totalImages": rows.len(), "missingAlt": missing, "emptyAlt": empty, "existingAlt": existing}),
        rows,
    })
}

fn parse_sitemap(xml: &str) -> Result<(bool, Vec<(String, String)>), String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut rows = Vec::new();
    let mut current_tag = String::new();
    let mut loc = String::new();
    let mut lastmod = String::new();
    let mut is_index = false;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                current_tag = String::from_utf8_lossy(e.local_name().as_ref()).to_ascii_lowercase();
                if current_tag == "sitemapindex" {
                    is_index = true;
                }
            }
            Ok(Event::Text(e)) => {
                let value = e.decode().map_err(|e| e.to_string())?.into_owned();
                if current_tag == "loc" {
                    loc = value;
                } else if current_tag == "lastmod" {
                    lastmod = value;
                }
            }
            Ok(Event::End(e)) => {
                let tag = String::from_utf8_lossy(e.local_name().as_ref()).to_ascii_lowercase();
                if tag == "url" || tag == "sitemap" {
                    if !loc.is_empty() {
                        rows.push((std::mem::take(&mut loc), std::mem::take(&mut lastmod)));
                    }
                }
                current_tag.clear();
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("Invalid sitemap XML: {e}")),
            _ => {}
        }
    }
    if rows.is_empty() {
        return Err("No sitemap URL entries were found".into());
    }
    Ok((is_index, rows))
}

async fn sitemap_scan(
    client: &Client,
    source: Url,
    max_links: usize,
) -> Result<WebScanResult, String> {
    let (final_url, response, redirects) = safe_get(client, source).await?;
    let source_status = response.status();
    if !source_status.is_success() {
        return Err(format!("Sitemap returned HTTP {source_status}"));
    }
    let body = response.text().await.map_err(|e| e.to_string())?;
    if body.len() > 10_000_000 {
        return Err("Sitemap is larger than the 10 MB audit limit".into());
    }
    let (is_index, entries) = parse_sitemap(&body)?;
    let total = entries.len();
    let mut rows = Vec::new();
    for (url, lastmod) in entries.into_iter().take(max_links.clamp(1, 250)) {
        let parsed = match Url::parse(&url) {
            Ok(v) => v,
            Err(_) => {
                rows.push(json!({"url":url,"status":"INVALID","httpStatus":0,"lastModified":lastmod,"error":"Invalid URL"}));
                continue;
            }
        };
        let result = safe_get(client, parsed).await;
        match result { Ok((resolved, response, count)) => rows.push(json!({"url":url,"resolvedUrl":resolved,"status":status_kind(response.status()),"httpStatus":response.status().as_u16(),"lastModified":lastmod,"redirects":count,"error":""})), Err(error) => rows.push(json!({"url":url,"status":"ERROR","httpStatus":0,"lastModified":lastmod,"error":error})) }
    }
    let errors = rows
        .iter()
        .filter(|r| r.get("status").and_then(Value::as_str) != Some("OK"))
        .count();
    Ok(WebScanResult {
        kind: "sitemap".into(),
        source_url: final_url.to_string(),
        summary: json!({"type": if is_index {"Sitemap Index"} else {"Sitemap"}, "totalUrls":total, "checked":rows.len(), "errors":errors, "redirects":redirects}),
        rows,
    })
}

async fn broken_scan(
    client: &Client,
    source: Url,
    max_pages: usize,
    max_links: usize,
) -> Result<WebScanResult, String> {
    let origin_host = source.host_str().unwrap_or("").to_string();
    let mut pages = vec![source.clone()];
    let mut seen_pages = HashSet::new();
    let mut links = HashSet::new();
    let link_selector = Selector::parse("a[href]").map_err(|e| e.to_string())?;
    while let Some(page) = pages.pop() {
        if seen_pages.len() >= max_pages.clamp(1, 25)
            || links.len() >= max_links.clamp(1, 250)
            || !seen_pages.insert(page.to_string())
        {
            continue;
        }
        let (_, response, _) = safe_get(client, page.clone()).await?;
        if !response.status().is_success() {
            continue;
        }
        let body = response.text().await.map_err(|e| e.to_string())?;
        if body.len() > 5_000_000 {
            continue;
        }
        let document = Html::parse_document(&body);
        for node in document.select(&link_selector) {
            let href = node.value().attr("href").unwrap_or("");
            if href.starts_with('#') || href.starts_with("mailto:") || href.starts_with("tel:") {
                continue;
            }
            if let Ok(mut link) = page.join(href) {
                link.set_fragment(None);
                if !matches!(link.scheme(), "http" | "https") {
                    continue;
                }
                if links.insert(link.to_string())
                    && link.host_str() == Some(origin_host.as_str())
                    && !seen_pages.contains(link.as_str())
                    && pages.len() < max_pages
                {
                    pages.push(link);
                }
                if links.len() >= max_links {
                    break;
                }
            }
        }
    }
    let mut rows = Vec::new();
    for link in links.into_iter().take(max_links.clamp(1, 250)) {
        let parsed = Url::parse(&link).map_err(|e| e.to_string())?;
        let checked = safe_get(client, parsed).await;
        match checked { Ok((resolved, response, redirects)) => rows.push(json!({"url":link,"resolvedUrl":resolved,"status":if redirects > 0 {"REDIRECT"} else {status_kind(response.status())},"httpStatus":response.status().as_u16(),"redirects":redirects,"error":""})), Err(error) => rows.push(json!({"url":link,"status": if error.to_ascii_lowercase().contains("timed out") {"TIMEOUT"} else {"ERROR"},"httpStatus":0,"redirects":0,"error":error})) }
    }
    rows.sort_by_key(|r| {
        r.get("status")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    });
    let ok = rows
        .iter()
        .filter(|r| r.get("status").and_then(Value::as_str) == Some("OK"))
        .count();
    let broken = rows.len() - ok;
    Ok(WebScanResult {
        kind: "broken".into(),
        source_url: source.to_string(),
        summary: json!({"pagesScanned":seen_pages.len(),"linksChecked":rows.len(),"ok":ok,"issues":broken}),
        rows,
    })
}

#[tauri::command]
pub async fn scan_website(request: WebScanRequest) -> Result<WebScanResult, String> {
    let source = Url::parse(request.url.trim()).map_err(|e| format!("Invalid URL: {e}"))?;
    validate_public_url(&source).await?;
    let client = client()?;
    match request.kind.as_str() {
        "alt" => alt_scan(&client, source).await,
        "sitemap" => sitemap_scan(&client, source, request.max_links).await,
        "broken" => broken_scan(&client, source, request.max_pages, request.max_links).await,
        _ => Err("Unknown web audit type".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blocks_private_ipv4_ranges() {
        assert!(is_private_ip("127.0.0.1".parse().unwrap()));
        assert!(is_private_ip("192.168.1.2".parse().unwrap()));
        assert!(!is_private_ip("1.1.1.1".parse().unwrap()));
    }
    #[test]
    fn parses_sitemap_and_index() {
        let (index, rows) = parse_sitemap("<sitemapindex><sitemap><loc>https://example.com/a.xml</loc><lastmod>2026-01-01</lastmod></sitemap></sitemapindex>").unwrap();
        assert!(index);
        assert_eq!(rows[0].0, "https://example.com/a.xml");
    }
}
