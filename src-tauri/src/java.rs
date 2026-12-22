use serde::Serialize;
use std::{env, fs, path::PathBuf, process::Command};

#[derive(Serialize)]
pub struct Java { pub path: String, pub version: String, pub major: u32 }

fn parse(output: &str) -> Option<(String, u32)> {
    let version = output.lines().find(|l| l.contains(" version \""))?.split('"').nth(1)?;
    let mut parts = version.split(|c: char| !c.is_ascii_digit());
    let mut major: u32 = parts.next()?.parse().ok()?;
    if major == 1 { major = parts.next()?.parse().ok()?; }
    Some((version.to_string(), major))
}

pub fn detect() -> Vec<Java> {
    let exe = if cfg!(windows) { "java.exe" } else { "java" };
    let mut found: Vec<PathBuf> = Vec::new();
    if let Some(home) = env::var_os("JAVA_HOME") { found.push(PathBuf::from(home).join("bin").join(exe)); }
    if let Some(path) = env::var_os("PATH") { found.extend(env::split_paths(&path).map(|p| p.join(exe))); }
    let roots: &[&str] = if cfg!(windows) {
        &["C:\\Program Files\\Java", "C:\\Program Files\\Eclipse Adoptium", "C:\\Program Files\\Microsoft"]
    } else { &["/usr/lib/jvm"] };
    for root in roots {
        if let Ok(dirs) = fs::read_dir(root) { found.extend(dirs.flatten().map(|d| d.path().join("bin").join(exe))); }
    }
    let mut real: Vec<PathBuf> = found.into_iter().filter(|p| p.is_file()).filter_map(|p| fs::canonicalize(p).ok()).collect();
    real.sort();
    real.dedup();
    real.into_iter().filter_map(|p| {
        let mut cmd = Command::new(&p);
        cmd.arg("-version");
        #[cfg(windows)]
        { use std::os::windows::process::CommandExt; cmd.creation_flags(0x0800_0000); }
        let out = cmd.output().ok()?;
        let (version, major) = parse(&String::from_utf8_lossy(&out.stderr))?;
        Some(Java { path: p.to_string_lossy().into_owned(), version, major })
    }).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn parses_old_and_new_versions() {
        assert_eq!(super::parse("openjdk version \"17.0.9\" 2023").unwrap().1, 17);
        assert_eq!(super::parse("java version \"1.8.0_392\"").unwrap().1, 8);
        assert!(super::parse("garbage").is_none());
    }
}
