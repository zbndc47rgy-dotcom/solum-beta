use crate::{instances::Instance, java, msa::Session};
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::{fs, io::Read, path::{Path, PathBuf}, process::Command, thread};

type R<T> = Result<T, String>;
fn err(e: impl std::fmt::Display) -> String { e.to_string() }
fn text(v: &Value) -> R<&str> { v.as_str().ok_or_else(|| "Неожиданный формат данных Mojang".to_string()) }
fn hash(d: &[u8]) -> String { format!("{:x}", Sha1::digest(d)) }

fn get(url: &str) -> R<Vec<u8>> {
    let mut data = Vec::new();
    ureq::get(url).timeout(std::time::Duration::from_secs(300)).call().map_err(err)?.into_reader().read_to_end(&mut data).map_err(err)?;
    Ok(data)
}

/// Skips files that are already correct; verifies SHA-1 before saving.
fn fetch(url: &str, sha: &str, path: &Path) -> R<()> {
    if fs::read(path).map(|d| hash(&d) == sha).unwrap_or(false) { return Ok(()); }
    let data = get(url)?;
    if hash(&data) != sha { return Err(format!("Повреждённая загрузка: {url}")); }
    fs::create_dir_all(path.parent().ok_or("Некорректный путь")?).map_err(err)?;
    let part = path.with_extension("part");
    fs::write(&part, data).map_err(err)?;
    fs::rename(part, path).map_err(err)
}

fn allowed(item: &Value) -> bool {
    let Some(rules) = item["rules"].as_array() else { return true };
    let mut ok = false;
    for r in rules {
        let os = &r["os"];
        if r.get("features").is_none()
            && os["name"].as_str().map_or(true, |n| n == std::env::consts::OS)
            && os["arch"].as_str() != Some("x86")
        { ok = r["action"] == "allow"; }
    }
    ok
}

fn args(list: &Value) -> Vec<String> {
    list.as_array().into_iter().flatten().filter(|a| allowed(a)).flat_map(|a| {
        let v = a.get("value").unwrap_or(a);
        match v.as_array() { Some(x) => x.clone(), None => vec![v.clone()] }
    }).filter_map(|v| v.as_str().map(String::from)).collect()
}

pub fn play(root: &Path, item: &Instance, session: Option<&Session>) -> R<()> {
    if item.loader != "vanilla" { return Err("Пока запускается только Vanilla".into()); }
    let manifest: Value = serde_json::from_slice(&get("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json")?).map_err(err)?;
    let entry = manifest["versions"].as_array().and_then(|l| l.iter().find(|v| v["id"] == item.version.as_str())).ok_or("Такой версии нет у Mojang")?;
    let dir = root.join("versions").join(&item.version);
    let json = dir.join(format!("{}.json", item.version));
    fetch(text(&entry["url"])?, text(&entry["sha1"])?, &json)?;
    let v: Value = serde_json::from_slice(&fs::read(&json).map_err(err)?).map_err(err)?;

    let major = v["javaVersion"]["majorVersion"].as_u64().ok_or("Версия слишком старая")?;
    let java = java::detect().into_iter().find(|j| u64::from(j.major) == major).ok_or(format!("Установите Java {major} (например, Temurin)"))?;

    let libs = root.join("libraries");
    let mut classpath: Vec<PathBuf> = Vec::new();
    for lib in v["libraries"].as_array().into_iter().flatten().filter(|l| allowed(l)) {
        if lib.get("natives").is_some() { return Err("Пока поддерживаются версии 1.19 и новее".into()); }
        let a = &lib["downloads"]["artifact"];
        let rel = text(&a["path"])?;
        if rel.contains("..") { return Err("Некорректный путь библиотеки".into()); }
        let path = libs.join(rel);
        fetch(text(&a["url"])?, text(&a["sha1"])?, &path)?;
        classpath.push(path);
    }
    let client = dir.join(format!("{}.jar", item.version));
    let c = &v["downloads"]["client"];
    fetch(text(&c["url"])?, text(&c["sha1"])?, &client)?;
    classpath.push(client);

    let assets = root.join("assets");
    let index_id = text(&v["assetIndex"]["id"])?;
    let index = assets.join("indexes").join(format!("{index_id}.json"));
    fetch(text(&v["assetIndex"]["url"])?, text(&v["assetIndex"]["sha1"])?, &index)?;
    let parsed: Value = serde_json::from_slice(&fs::read(&index).map_err(err)?).map_err(err)?;
    let mut hashes: Vec<&str> = parsed["objects"].as_object().into_iter().flatten()
        .filter_map(|(_, o)| o["hash"].as_str())
        .filter(|h| h.len() == 40 && h.bytes().all(|b| b.is_ascii_hexdigit())).collect();
    hashes.sort();
    hashes.dedup();
    let objects = assets.join("objects");
    thread::scope(|s| {
        let jobs: Vec<_> = hashes.chunks(hashes.len() / 8 + 1).map(|chunk| {
            let objects = &objects;
            s.spawn(move || chunk.iter().try_for_each(|h| {
                let p = &h[..2];
                fetch(&format!("https://resources.download.minecraft.net/{p}/{h}"), h, &objects.join(p).join(h))
            }))
        }).collect();
        jobs.into_iter().try_for_each(|j| j.join().map_err(|_| "Сбой загрузки".to_string())?)
    })?;

    let game = root.join("instances").join(&item.id).join("minecraft");
    let natives = dir.join("natives");
    fs::create_dir_all(&natives).map_err(err)?;
    let cp = std::env::join_paths(&classpath).map_err(err)?.to_string_lossy().into_owned();
    let s = |p: &Path| p.to_string_lossy().into_owned();
    let values = [
        ("auth_player_name", session.map_or("Demo".to_string(), |s| s.name.clone())), ("version_name", item.version.clone()),
        ("game_directory", s(&game)), ("assets_root", s(&assets)), ("assets_index_name", index_id.to_string()),
        ("auth_uuid", session.map_or("0".repeat(32), |s| s.uuid.clone())), ("auth_access_token", session.map_or("0".to_string(), |s| s.token.clone())), ("clientid", "0".into()), ("auth_xuid", "0".into()),
        ("user_type", if session.is_some() { "msa" } else { "legacy" }.into()), ("version_type", "release".into()), ("natives_directory", s(&natives)),
        ("launcher_name", "SOLUM".into()), ("launcher_version", env!("CARGO_PKG_VERSION").into()), ("classpath", cp),
    ];
    let fill = |a: String| values.iter().fold(a, |a, (k, v)| a.replace(&format!("${{{k}}}"), v));
    let log = fs::File::create(game.join("launch.log")).map_err(err)?;
    Command::new(&java.path)
        .arg(format!("-Xmx{}G", item.memory_gb))
        .args(args(&v["arguments"]["jvm"]).into_iter().map(&fill))
        .arg(text(&v["mainClass"])?)
        .args(args(&v["arguments"]["game"]).into_iter().map(&fill))
        .args(session.is_none().then_some("--demo"))
        .current_dir(&game)
        .stdout(log.try_clone().map_err(err)?)
        .stderr(log)
        .spawn().map_err(err)?;
    Ok(())
}
