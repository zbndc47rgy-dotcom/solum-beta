//! Microsoft device-code sign-in. Tokens stay in memory only.
use serde::Serialize;
use serde_json::{json, Value};
use std::{thread, time::{Duration, Instant}};

#[derive(Clone)]
pub struct Session { pub name: String, pub uuid: String, pub token: String }
pub type State = std::sync::Mutex<Option<Session>>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Code { user_code: String, verification_uri: String, device_code: String, interval: u64 }

const TOKEN: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";

fn read(r: Result<ureq::Response, ureq::Error>) -> Result<Value, String> {
    match r {
        Ok(r) => serde_json::from_str(&r.into_string().map_err(|e| e.to_string())?).map_err(|e| e.to_string()),
        Err(ureq::Error::Status(code, r)) => Err(format!("Ошибка {code}: {}", r.into_string().unwrap_or_default())),
        Err(e) => Err(e.to_string()),
    }
}
fn post(url: &str, body: Value) -> Result<Value, String> {
    read(ureq::post(url).set("Content-Type", "application/json").set("Accept", "application/json").send_string(&body.to_string()))
}
fn get(url: &str, token: &str) -> Result<Value, String> {
    read(ureq::get(url).set("Authorization", &format!("Bearer {token}")).call())
}
fn field(v: &Value, pointer: &str) -> Result<String, String> {
    v.pointer(pointer).and_then(Value::as_str).map(String::from).ok_or_else(|| format!("Нет поля {pointer} в ответе"))
}

pub fn start(client_id: &str) -> Result<Code, String> {
    let v = read(ureq::post("https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode")
        .send_form(&[("client_id", client_id), ("scope", "XboxLive.signin")]))?;
    Ok(Code { user_code: field(&v, "/user_code")?, verification_uri: field(&v, "/verification_uri")?, device_code: field(&v, "/device_code")?, interval: v["interval"].as_u64().unwrap_or(5) })
}

pub fn finish(client_id: &str, device_code: &str, interval: u64) -> Result<Session, String> {
    let started = Instant::now();
    let mut wait = interval.clamp(5, 30);
    let ms = loop {
        if started.elapsed() > Duration::from_secs(900) { return Err("Код входа истёк".into()); }
        thread::sleep(Duration::from_secs(wait));
        match read(ureq::post(TOKEN).send_form(&[("grant_type", "urn:ietf:params:oauth:grant-type:device_code"), ("client_id", client_id), ("device_code", device_code)])) {
            Ok(v) => break field(&v, "/access_token")?,
            Err(e) if e.contains("authorization_pending") => {}
            Err(e) if e.contains("slow_down") => wait += 5,
            Err(e) => return Err(e),
        }
    };
    let xbl = post("https://user.auth.xboxlive.com/user/authenticate", json!({
        "Properties": { "AuthMethod": "RPS", "SiteName": "user.auth.xboxlive.com", "RpsTicket": format!("d={ms}") },
        "RelyingParty": "http://auth.xboxlive.com", "TokenType": "JWT" }))?;
    let xsts = post("https://xsts.auth.xboxlive.com/xsts/authorize", json!({
        "Properties": { "SandboxId": "RETAIL", "UserTokens": [field(&xbl, "/Token")?] },
        "RelyingParty": "rp://api.minecraftservices.com/", "TokenType": "JWT" }))?;
    let identity = format!("XBL3.0 x={};{}", field(&xsts, "/DisplayClaims/xui/0/uhs")?, field(&xsts, "/Token")?);
    let mc = post("https://api.minecraftservices.com/authentication/login_with_xbox", json!({ "identityToken": identity }))?;
    let token = field(&mc, "/access_token")?;
    let owned = get("https://api.minecraftservices.com/entitlements/mcstore", &token)?;
    let owns = owned["items"].as_array().into_iter().flatten().any(|i| i["name"] == "game_minecraft" || i["name"] == "product_minecraft");
    if !owns { return Err("На этом аккаунте нет Minecraft Java Edition".into()); }
    let p = get("https://api.minecraftservices.com/minecraft/profile", &token)?;
    Ok(Session { name: field(&p, "/name")?, uuid: field(&p, "/id")?, token })
}
