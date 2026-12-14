#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use tauri::{WebviewBuilder, WebviewUrl, WindowBuilder};

#[derive(Serialize, Clone)]
struct SearchResult {
    title: String,
    url: String,
    snippet: String,
}

#[tauri::command]
async fn search(q: String) -> Result<Vec<SearchResult>, String> {
    match search_bing(&q).await {
        Ok(r) if !r.is_empty() => Ok(r),
        _ => search_ddg(&q).await,
    }
}

async fn search_bing(q: &str) -> Result<Vec<SearchResult>, String> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36")
        .build()
        .map_err(|e| e.to_string())?;
    let url = format!("https://www.bing.com/search?q={}", urlencoding::encode(q));
    let html = client.get(&url).send().await.map_err(|e| e.to_string())?.text().await.map_err(|e| e.to_string())?;
    Ok(parse_bing(&html))
}

fn parse_bing(html: &str) -> Vec<SearchResult> {
    let document = scraper::Html::parse_document(html);
    let item_sel = scraper::Selector::parse("li.b_algo").unwrap();
    let title_sel = scraper::Selector::parse("h2 a").unwrap();
    let snippet_sel = scraper::Selector::parse("p").unwrap();
    let mut results = Vec::new();
    for item in document.select(&item_sel) {
        if let Some(a) = item.select(&title_sel).next() {
            let title = a.text().collect::<String>().trim().to_string();
            let url = a.value().attr("href").unwrap_or("").to_string();
            let snippet = item.select(&snippet_sel).next().map(|p| p.text().collect::<String>().trim().to_string()).unwrap_or_default();
            if !title.is_empty() && !url.is_empty() {
                results.push(SearchResult { title, url, snippet });
            }
        }
    }
    results
}

async fn search_ddg(q: &str) -> Result<Vec<SearchResult>, String> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36")
        .build()
        .map_err(|e| e.to_string())?;
    let url = format!("https://html.duckduckgo.com/html/?q={}", urlencoding::encode(q));
    let html = client.get(&url).send().await.map_err(|e| e.to_string())?.text().await.map_err(|e| e.to_string())?;
    Ok(parse_ddg(&html))
}

fn parse_ddg(html: &str) -> Vec<SearchResult> {
    let document = scraper::Html::parse_document(html);
    let item_sel = scraper::Selector::parse("div.result").unwrap();
    let title_sel = scraper::Selector::parse("a.result__a").unwrap();
    let snippet_sel = scraper::Selector::parse("a.result__snippet").unwrap();
    let mut results = Vec::new();
    for item in document.select(&item_sel) {
        if let Some(a) = item.select(&title_sel).next() {
            let title = a.text().collect::<String>().trim().to_string();
            let href = a.value().attr("href").unwrap_or("").to_string();
            let url = decode_ddg_url(&href);
            let snippet = item.select(&snippet_sel).next().map(|p| p.text().collect::<String>().trim().to_string()).unwrap_or_default();
            if !title.is_empty() && !url.is_empty() {
                results.push(SearchResult { title, url, snippet });
            }
        }
    }
    results
}

fn decode_ddg_url(href: &str) -> String {
    if let Some(start) = href.find("uddg=") {
        let rest = &href[start + 5..];
        let end = rest.find('&').unwrap_or(rest.len());
        let encoded = &rest[..end];
        if let Ok(decoded) = urlencoding::decode(encoded) {
            return decoded.to_string();
        }
    }
    href.to_string()
}

#[tauri::command]
fn navigate(window: tauri::Window, url: String) {
    if let Some(webview) = window.get_webview("browser") {
        if let Ok(parsed) = url.parse() {
            let _ = webview.navigate(parsed);
        }
    }
}

#[tauri::command]
fn go_back(window: tauri::Window) {
    if let Some(webview) = window.get_webview("browser") {
        let _ = webview.evaluate("history.back()");
    }
}

#[tauri::command]
fn go_forward(window: tauri::Window) {
    if let Some(webview) = window.get_webview("browser") {
        let _ = webview.evaluate("history.forward()");
    }
}

#[tauri::command]
fn reload_page(window: tauri::Window) {
    if let Some(webview) = window.get_webview("browser") {
        let _ = webview.reload();
    }
}

#[tauri::command]
fn set_browser_bounds(window: tauri::Window, width: u32, height: u32) {
    if let Some(webview) = window.get_webview("browser") {
        let rect = tauri::Rect {
            position: tauri::Position::Physical(tauri::PhysicalPosition { x: 0, y: 56 }),
            size: tauri::PhysicalSize { width, height },
        };
        let _ = webview.set_bounds(rect);
    }
}

#[tauri::command]
fn hide_browser(window: tauri::Window) {
    if let Some(webview) = window.get_webview("browser") {
        let rect = tauri::Rect {
            position: tauri::Position::Physical(tauri::PhysicalPosition { x: 0, y: 56 }),
            size: tauri::PhysicalSize { width: 0, height: 0 },
        };
        let _ = webview.set_bounds(rect);
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![search, navigate, go_back, go_forward, reload_page, set_browser_bounds, hide_browser])
        .setup(|app| {
            let window = WindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("VORTEX Browser")
                .inner_size(1280.0, 800.0)
                .build()?;

            let browser = WebviewBuilder::new("browser", WebviewUrl::External("https://www.bing.com".parse().unwrap()))
                .set_bounds(tauri::Rect {
                    position: tauri::Position::Physical(tauri::PhysicalPosition { x: 0, y: 56 }),
                    size: tauri::PhysicalSize { width: 1280, height: 744 },
                })
                .build(&window)?;

            let _ = browser;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running VORTEX");
}
