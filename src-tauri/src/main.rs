#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use tauri::{Manager, WebviewBuilder, WebviewUrl, WindowBuilder};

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
fn navigate(app: tauri::AppHandle, url: String) {
    if let Some(webview) = app.get_webview("browser") {
        if let Ok(parsed) = url.parse() {
            let _ = webview.navigate(parsed);
        }
    }
}

#[tauri::command]
fn go_back(app: tauri::AppHandle) {
    if let Some(webview) = app.get_webview("browser") {
        let _ = webview.evaluate("history.back()");
    }
}

#[tauri::command]
fn go_forward(app: tauri::AppHandle) {
    if let Some(webview) = app.get_webview("browser") {
        let _ = webview.evaluate("history.forward()");
    }
}

#[tauri::command]
fn reload_page(app: tauri::AppHandle) {
    if let Some(webview) = app.get_webview("browser") {
        let _ = webview.reload();
    }
}

#[tauri::command]
fn set_browser_bounds(app: tauri::AppHandle, width: u32, height: u32) {
    if let Some(webview) = app.get_webview("browser") {
        let rect = tauri::Rect {
            position: tauri::Position::Physical(tauri::PhysicalPosition { x: 0, y: 56 }),
            size: tauri::Size::Physical(tauri::PhysicalSize { width, height }),
        };
        let _ = webview.set_bounds(rect);
        let _ = webview.show();
    }
}

#[tauri::command]
fn hide_browser(app: tauri::AppHandle) {
    if let Some(webview) = app.get_webview("browser") {
        let _ = webview.hide();
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![search, navigate, go_back, go_forward, reload_page, set_browser_bounds, hide_browser])
        .setup(|app| {
            let window = WindowBuilder::new(app, "main")
                .title("VORTEX Browser")
                .inner_size(1280.0, 800.0)
                .build()?;

            let _ui = window.add_child(
                WebviewBuilder::new("ui", WebviewUrl::App("index.html".into())),
                tauri::Position::Physical(tauri::PhysicalPosition { x: 0, y: 0 }),
                tauri::Size::Physical(tauri::PhysicalSize { width: 1280, height: 800 }),
            )?;

            let browser = window.add_child(
                WebviewBuilder::new("browser", WebviewUrl::External("https://www.bing.com".parse().unwrap())),
                tauri::Position::Physical(tauri::PhysicalPosition { x: 0, y: 56 }),
                tauri::Size::Physical(tauri::PhysicalSize { width: 1280, height: 744 }),
            )?;

            let _ = browser.hide();

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running VORTEX");
}
