use serde::{Deserialize, Serialize};
use std::{collections::hash_map::RandomState, fs, hash::{BuildHasher, Hasher}, io::{Read, Write}, net::TcpListener, path::Path, process::Command, thread, time::{Duration, Instant}};

const REDIRECT: &str = "http://127.0.0.1:25585/ely";

#[derive(Serialize, Deserialize)]
pub struct Account { pub username: String, pub uuid: String }

fn err(e: impl std::fmt::Display) -> String { e.to_string() }
fn random() -> String { format!("{:016x}", RandomState::new().build_hasher().finish()) }

fn param<'a>(query: &'a str, key: &str) -> Option<&'a str> {
    query.split('&').filter_map(|p| p.split_once('=')).find(|(k, _)| *k == key).map(|(_, v)| v)
}

fn wait_code(listener: TcpListener, state: &str) -> Result<String, String> {
    listener.set_nonblocking(true).map_err(err)?;
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(180) {
        let Ok((mut stream, _)) = listener.accept() else { thread::sleep(Duration::from_millis(100)); continue };
        stream.set_nonblocking(false).map_err(err)?;
        stream.set_read_timeout(Some(Duration::from_secs(5))).map_err(err)?;
        let mut buf = [0u8; 4096];
        let n = stream.read(&mut buf).unwrap_or(0);
        let request = String::from_utf8_lossy(&buf[..n]);
        let Some(query) = request.split_whitespace().nth(1).and_then(|t| t.strip_prefix("/ely?")) else { continue };
        if param(query, "state") != Some(state) { continue; }
        let _ = stream.write_all("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nConnection: close\r\n\r\nМожно вернуться в SOLUM.".as_bytes());
        return param(query, "code").map(String::from).ok_or_else(|| "Вход отменён".to_string());
    }
    Err("Время ожидания входа истекло".into())
}

pub fn login(root: &Path, client_id: &str, secret: &str) -> Result<Account, String> {
    if client_id.is_empty() || secret.is_empty() || !client_id.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c)) {
        return Err("Проверьте clientId и clientSecret".into());
    }
    let listener = TcpListener::bind("127.0.0.1:25585").map_err(err)?;
    let state = random() + &random();
    let url = format!("https://account.ely.by/oauth2/v1?client_id={client_id}&redirect_uri=http%3A%2F%2F127.0.0.1%3A25585%2Fely&response_type=code&scope=account_info&state={state}");
    let mut open = if cfg!(windows) {
        let mut c = Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else { Command::new("xdg-open") };
    open.arg(url).spawn().map_err(err)?;
    let code = wait_code(listener, &state)?;
    let token = ureq::post("https://account.ely.by/api/oauth2/v1/token")
        .send_form(&[("client_id", client_id), ("client_secret", secret), ("redirect_uri", REDIRECT), ("grant_type", "authorization_code"), ("code", &code)])
        .map_err(err)?.into_string().map_err(err)?;
    let token: serde_json::Value = serde_json::from_str(&token).map_err(err)?;
    let access = token["access_token"].as_str().ok_or("Ely.by не вернул токен")?;
    let info = ureq::get("https://account.ely.by/api/account/v1/info")
        .set("Authorization", &format!("Bearer {access}"))
        .call().map_err(err)?.into_string().map_err(err)?;
    let account: Account = serde_json::from_str(&info).map_err(err)?;
    fs::create_dir_all(root).map_err(err)?;
    fs::write(root.join("ely.json"), serde_json::to_vec(&account).map_err(err)?).map_err(err)?;
    Ok(account)
}

pub fn current(root: &Path) -> Option<Account> {
    serde_json::from_slice(&fs::read(root.join("ely.json")).ok()?).ok()
}

pub fn logout(root: &Path) -> Result<(), String> {
    fs::remove_file(root.join("ely.json")).map_err(err)
}
