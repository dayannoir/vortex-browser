#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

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
    if let Some(main) = app.get_webview_window("main") {
        let size = main.inner_size().unwrap_or(tauri::PhysicalSize { width: 1280, height: 800 });
        let pos = main.outer_position().unwrap_or(tauri::PhysicalPosition { x: 0, y: 0 });
        let width = size.width;
        let height = size.height;
        let _ = main.set_size(tauri::Size::Physical(tauri::PhysicalSize { width, height: 56 }));
        if let Some(browser) = app.get_webview_window("browser") {
            let _ = browser.set_position(tauri::Position::Physical(tauri::PhysicalPosition { x: pos.x, y: pos.y + 56 }));
            let _ = browser.set_size(tauri::Size::Physical(tauri::PhysicalSize { width, height: height.saturating_sub(56) }));
            let _ = browser.show();
            let _ = browser.set_focus();
            if let Ok(parsed) = url.parse() {
                let _ = browser.navigate(parsed);
            }
        }
    }
}

#[tauri::command]
fn go_back(app: tauri::AppHandle) {
    if let Some(browser) = app.get_webview_window("browser") {
        let _ = browser.evaluate("history.back()");
    }
}

#[tauri::command]
fn go_forward(app: tauri::AppHandle) {
    if let Some(browser) = app.get_webview_window("browser") {
        let _ = browser.evaluate("history.forward()");
    }
}

#[tauri::command]
fn reload_page(app: tauri::AppHandle) {
    if let Some(browser) = app.get_webview_window("browser") {
        let _ = browser.reload();
    }
}

#[tauri::command]
fn hide_browser(app: tauri::AppHandle) {
    if let Some(browser) = app.get_webview_window("browser") {
        let _ = browser.hide();
    }
    if let Some(main) = app.get_webview_window("main") {
        let size = main.inner_size().unwrap_or(tauri::PhysicalSize { width: 1280, height: 56 });
        let _ = main.set_size(tauri::Size::Physical(tauri::PhysicalSize { width: size.width, height: 800 }));
    }
}

#[tauri::command]
fn close_window(app: tauri::AppHandle) {
    app.exit(0);
}

#[tauri::command]
fn minimize_window(app: tauri::AppHandle) {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.minimize();
    }
    if let Some(browser) = app.get_webview_window("browser") {
        let _ = browser.minimize();
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![search, navigate, go_back, go_forward, reload_page, hide_browser, close_window, minimize_window])
        .setup(|app| {
            let _main = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("VORTEX Browser")
                .inner_size(1280.0, 800.0)
                .decorations(false)
                .build()?;

            let _browser = WebviewWindowBuilder::new(app, "browser", WebviewUrl::External("https://www.bing.com".parse().unwrap()))
                .title("VORTEX Browser")
                .inner_size(1280.0, 744.0)
                .decorations(false)
                .visible(false)
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running VORTEX");
}
