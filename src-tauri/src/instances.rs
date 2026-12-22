use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path, time::{SystemTime, UNIX_EPOCH}};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Instance { pub id: String, pub name: String, pub version: String, pub loader: String, pub memory_gb: u8 }

fn now() -> u128 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0) }
fn err(e: impl std::fmt::Display) -> String { e.to_string() }

pub fn create(root: &Path, name: &str, version: &str, loader: &str, memory_gb: u8) -> Result<Instance, String> {
    let (name, version) = (name.trim(), version.trim());
    if name.is_empty() || name.chars().count() > 48 { return Err("Название: от 1 до 48 символов".into()); }
    if version.is_empty() || version.len() > 32 || !version.chars().all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c)) {
        return Err("Некорректная версия Minecraft".into());
    }
    if !["vanilla", "fabric", "forge", "neoforge", "quilt"].contains(&loader) { return Err("Неизвестный загрузчик".into()); }
    if !(1..=64).contains(&memory_gb) { return Err("Память: от 1 до 64 ГБ".into()); }
    let item = Instance { id: format!("i{}", now()), name: name.into(), version: version.into(), loader: loader.into(), memory_gb };
    let dir = root.join(&item.id);
    fs::create_dir_all(dir.join("minecraft")).map_err(err)?;
    fs::write(dir.join("instance.json"), serde_json::to_vec_pretty(&item).map_err(err)?).map_err(err)?;
    Ok(item)
}

pub fn list(root: &Path) -> Result<Vec<Instance>, String> {
    let entries = match fs::read_dir(root) {
        Ok(e) => e,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(err(e)),
    };
    let mut items: Vec<Instance> = entries.flatten()
        .filter_map(|e| fs::read(e.path().join("instance.json")).ok())
        .filter_map(|b| serde_json::from_slice(&b).ok())
        .collect();
    items.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(items)
}

/// Moves the instance to `trash`; user data is never erased.
pub fn remove(root: &Path, trash: &Path, id: &str) -> Result<(), String> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric()) { return Err("Некорректный идентификатор".into()); }
    fs::create_dir_all(trash).map_err(err)?;
    fs::rename(root.join(id), trash.join(format!("{id}-{}", now()))).map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_validation() {
        let base = std::env::temp_dir().join(format!("solum-{}", now()));
        let (root, trash) = (base.join("instances"), base.join("trash"));
        assert!(list(&root).unwrap().is_empty());
        assert!(create(&root, "a", "../x", "vanilla", 4).is_err());
        let i = create(&root, "Мир", "1.21.4", "fabric", 4).unwrap();
        assert_eq!(list(&root).unwrap().len(), 1);
        assert!(remove(&root, &trash, "..").is_err());
        remove(&root, &trash, &i.id).unwrap();
        assert!(list(&root).unwrap().is_empty());
        assert_eq!(fs::read_dir(&trash).unwrap().count(), 1);
        fs::remove_dir_all(base).unwrap();
    }
}
