//! Prism Launcher's files: `prismlauncher.cfg`, the instance folders with their `instance.cfg`, and
//! how Questkeep starts Prism. No SDK calls in here (only its model types), so `cargo test` covers
//! it natively against real folders.
//!
//! Prism keeps its settings in `prismlauncher.cfg` in its data folder (`%APPDATA%\PrismLauncher`,
//! `~/.local/share/PrismLauncher`, the Flatpak folder, or the program folder of a portable
//! install). `InstanceDir` and `IconsDir` there may move the instances and icons anywhere
//! (relative paths are relative to the data folder). An instance is a folder with an
//! `instance.cfg` (`[General]`: `name`, `iconKey`, `totalTimePlayed` in seconds, `lastLaunchTime`
//! in milliseconds); its id is the folder name, which `prismlauncher --launch <id>` takes.
//!
//! This is the logic of Questkeep's former built-in Prism store (`crates/stores/prism`), kept
//! exactly where it decides what Questkeep stores (game ids, names, playtime, the play action), so
//! games imported by the built-in store keep matching. Paths are strings as the plugin sees them
//! (below `/host`); a mapper turns paths read from Prism's settings into such paths.

use std::collections::HashMap;
use std::path::Path;

use chrono::DateTime;
use questkeep_plugin_sdk::model::{ImportedGame, PlayAction, TrackingMode};

/// Image types the icon pipeline can decode, in Prism's order of preference.
pub const ICON_EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "ico"];

/// How Prism is started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrismCommand {
    /// The program as the plugin sees it (`/host/...`), or a bare name (`flatpak`).
    pub program: String,
    /// Arguments before Prism's own (`run org.prismlauncher.PrismLauncher` for Flatpak).
    pub prefix: Vec<String>,
}

/// Where Prism lives on this machine.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrismPaths {
    /// The data folder (holds `prismlauncher.cfg`), as the plugin sees it.
    pub data_dir: Option<String>,
    pub command: Option<PrismCommand>,
}

/// Turns a path written in Prism's settings (a path of this PC) into one the plugin can read;
/// `None` when it cannot see it. In Questkeep this is the SDK's `host_path`.
pub type PathMapper = fn(&str) -> Option<String>;

/// One value of Prism's INI files: optional surrounding quotes and backslash escapes.
fn ini_value(raw: &str) -> String {
    let raw = raw.trim();
    let inner = raw
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or(raw);
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

/// The keys of the `[General]` section (or of a file without sections).
pub fn parse_ini(text: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let mut section = String::from("General");
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(['#', ';']) {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.to_string();
            continue;
        }
        if section != "General" {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            out.insert(key.trim().to_string(), ini_value(value));
        }
    }
    out
}

/// One instance folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instance {
    /// The folder name.
    pub id: String,
    /// The folder, as the plugin sees it.
    pub dir: String,
    pub name: String,
    pub icon_key: Option<String>,
    pub total_seconds: Option<u64>,
    pub last_launch_ms: Option<i64>,
}

/// The last part of a path (either separator).
fn file_name(path: &str) -> Option<&str> {
    path.trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
        .filter(|n| !n.is_empty())
}

pub fn read_instance(dir: &str) -> Option<Instance> {
    let id = file_name(dir)?.to_string();
    if id.starts_with(['.', '_']) {
        return None;
    }
    let cfg = parse_ini(&std::fs::read_to_string(format!("{dir}/instance.cfg")).ok()?);
    let text = |key: &str| {
        cfg.get(key)
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    };
    Some(Instance {
        name: text("name").unwrap_or_else(|| id.clone()),
        icon_key: text("iconKey").filter(|k| k != "default"),
        total_seconds: text("totalTimePlayed").and_then(|v| v.parse().ok()),
        last_launch_ms: text("lastLaunchTime")
            .and_then(|v| v.parse().ok())
            .filter(|&ms| ms > 0),
        dir: dir.to_string(),
        id,
    })
}

/// Whether a path from Prism's settings is absolute on this platform (`PathBuf::is_absolute`).
fn is_absolute(path: &str, windows: bool) -> bool {
    if windows {
        let b = path.as_bytes();
        let drive = b.len() >= 3
            && b[0].is_ascii_alphabetic()
            && b[1] == b':'
            && matches!(b[2], b'\\' | b'/');
        drive || path.starts_with(r"\\") || path.starts_with("//")
    } else {
        path.starts_with('/')
    }
}

/// `a/./b/../c` as `a/c`, so the path has no `..` part (Questkeep does not translate those).
fn normalize(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    if path.starts_with('/') {
        format!("/{joined}")
    } else {
        joined
    }
}

/// Quotes arguments with spaces or quotes and joins them, like the built-in store.
fn join_args(args: &[String]) -> String {
    args.iter()
        .map(|a| {
            if a.contains([' ', '"']) {
                format!("\"{}\"", a.replace('"', "\\\""))
            } else {
                a.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Prism on this machine, with how its paths become paths the plugin can read.
#[derive(Debug, Clone)]
pub struct Prism {
    pub paths: PrismPaths,
    /// Windows path rules for the settings (drive letters, `\`).
    pub windows: bool,
    pub visible: PathMapper,
}

impl Prism {
    fn settings(&self) -> HashMap<String, String> {
        self.paths
            .data_dir
            .as_ref()
            .and_then(|d| std::fs::read_to_string(format!("{d}/prismlauncher.cfg")).ok())
            .map(|text| parse_ini(&text))
            .unwrap_or_default()
    }

    /// A folder setting of `prismlauncher.cfg`, relative to the data folder unless absolute.
    /// `Ok(None)` without a data folder; `Err` with the setting when the plugin cannot see it (a
    /// network share).
    fn folder(
        &self,
        settings: &HashMap<String, String>,
        key: &str,
        default: &str,
    ) -> Result<Option<String>, String> {
        let Some(data) = self.paths.data_dir.as_ref() else {
            return Ok(None);
        };
        let value = settings
            .get(key)
            .map(|v| v.trim())
            .filter(|v| !v.is_empty())
            .unwrap_or(default);
        if is_absolute(value, self.windows) {
            return (self.visible)(value)
                .map(|p| Some(normalize(&p)))
                .ok_or_else(|| value.to_string());
        }
        let relative = if self.windows {
            value.replace('\\', "/")
        } else {
            value.to_string()
        };
        Ok(Some(normalize(&format!("{data}/{relative}"))))
    }

    /// Every instance, sorted by name like the built-in store.
    pub fn instances(&self) -> Result<Vec<Instance>, ScanError> {
        let settings = self.settings();
        let root = match self.folder(&settings, "InstanceDir", "instances") {
            Ok(Some(root)) => root,
            Ok(None) => return Err(ScanError::NotFound),
            Err(setting) => return Err(ScanError::Unreachable(setting)),
        };
        let entries = match std::fs::read_dir(&root) {
            Ok(entries) => entries,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(err) => return Err(ScanError::Io(root, err.to_string())),
        };
        let mut instances: Vec<Instance> = entries
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .filter_map(|e| {
                let name = e.file_name().into_string().ok()?;
                read_instance(&format!("{root}/{name}"))
            })
            .collect();
        instances.sort_by_cached_key(|i| (i.name.to_lowercase(), i.id.clone()));
        Ok(instances)
    }

    /// `prismlauncher --launch <id>` (with the Flatpak prefix), tracked by the Java process that
    /// runs in the instance folder.
    pub fn play_action(&self, instance: &Instance) -> Option<PlayAction> {
        let command = self.paths.command.as_ref()?;
        let mut args: Vec<String> = command.prefix.clone();
        args.push("--launch".into());
        args.push(instance.id.clone());
        let mut action = PlayAction::file(command.program.clone());
        action.args = Some(join_args(&args));
        // Prism hands the launch to its running window and exits, and Minecraft runs in Java,
        // so the session is the Java process (Prism also records the playtime itself). Prism
        // starts it in `<instance>/minecraft` (or `.minecraft`) and passes that folder; Sodium
        // rewrites the arguments on Windows, so the working directory is what stays. Matching
        // `javaw.exe` by name would count any Java program, Prism's own helpers included.
        action.tracking = TrackingMode::CommandLine;
        action.tracking_path = Some(instance.dir.clone());
        Some(action)
    }

    pub fn to_game(&self, instance: &Instance) -> ImportedGame {
        ImportedGame {
            install_dir: Some(instance.dir.clone()),
            play_action: self.play_action(instance),
            playtime_seconds: instance.total_seconds,
            last_played: instance
                .last_launch_ms
                .and_then(DateTime::from_timestamp_millis),
            ..ImportedGame::installed(instance.id.clone(), instance.name.clone())
        }
    }

    /// Starts Prism itself (with the Flatpak prefix, if any), when the program was found.
    pub fn launcher(&self) -> Option<PlayAction> {
        let command = self.paths.command.as_ref()?;
        let mut action = PlayAction::file(command.program.clone());
        action.args = Some(join_args(&command.prefix)).filter(|a| !a.is_empty());
        Some(action)
    }

    /// The instance's own icon: the file `iconKey` names in the icons folder, else an icon file
    /// in the instance folder. Prism's built-in icons live inside the program, not on disk.
    pub fn icon_files(&self, source_game_id: &str) -> Vec<String> {
        // An instance id is one folder name.
        if source_game_id.is_empty() || source_game_id.contains(['/', '\\']) {
            return Vec::new();
        }
        let settings = self.settings();
        let Ok(Some(root)) = self.folder(&settings, "InstanceDir", "instances") else {
            return Vec::new();
        };
        let Some(instance) = read_instance(&format!("{root}/{source_game_id}")) else {
            return Vec::new();
        };
        let is_file = |p: &String| Path::new(p).is_file();
        let mut candidates = Vec::new();
        if let (Some(key), Ok(Some(icons))) = (
            &instance.icon_key,
            self.folder(&settings, "IconsDir", "icons"),
        ) && !key.contains(['/', '\\'])
        {
            candidates.extend(
                ICON_EXTENSIONS
                    .iter()
                    .map(|ext| format!("{icons}/{key}.{ext}"))
                    .filter(is_file),
            );
        }
        candidates.extend(
            ICON_EXTENSIONS
                .iter()
                .map(|ext| format!("{}/icon.{ext}", instance.dir))
                .filter(is_file),
        );
        candidates
    }
}

/// Why the instances could not be listed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanError {
    /// No data folder.
    NotFound,
    /// `InstanceDir` names a folder the plugin cannot see (the setting's value).
    Unreachable(String),
    /// The instances folder could not be read.
    Io(String, String),
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    /// The path as is when absolute: native tests read the real folders.
    fn same(path: &str) -> Option<String> {
        Some(path.replace('\\', "/"))
    }

    fn write(path: &str, text: &str) {
        fs::create_dir_all(Path::new(path).parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    struct Temp(String);

    impl Temp {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("prism-test-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Self(dir.to_string_lossy().replace('\\', "/"))
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn prism(data: &str) -> Prism {
        Prism {
            paths: PrismPaths {
                data_dir: Some(data.to_string()),
                command: Some(PrismCommand {
                    program: "prismlauncher.exe".into(),
                    prefix: Vec::new(),
                }),
            },
            windows: true,
            visible: same,
        }
    }

    #[test]
    fn reads_ini_values() {
        let cfg =
            parse_ini("[General]\nname=\"FTB \\\"StoneBlock\\\" 4\"\nempty=\n[UI]\nname=ignored\n");
        assert_eq!(cfg["name"], "FTB \"StoneBlock\" 4");
        assert_eq!(cfg["empty"], "");
        assert_eq!(parse_ini("a=b")["a"], "b");
    }

    #[test]
    fn honours_moved_instance_and_icon_folders() {
        let tmp = Temp::new("moved");
        let instances = format!("{}/elsewhere", tmp.0);
        let data = format!("{}/PrismLauncher", tmp.0);
        write(
            &format!("{data}/prismlauncher.cfg"),
            &format!("[General]\nConfigVersion=1.3\nInstanceDir={instances}\nIconsDir=icons2\n"),
        );
        write(
            &format!("{instances}/ATM10/instance.cfg"),
            "[General]\nname=All the Mods 10\niconKey=curseforge_1\n",
        );
        write(
            &format!("{instances}/Awd/instance.cfg"),
            "[General]\nname=Awd Pack\n",
        );
        write(&format!("{instances}/Awd/icon.ico"), "ico");
        write(&format!("{data}/icons2/curseforge_1.jpg"), "jpg");
        // The setting is a path of this PC.
        let prism = Prism {
            windows: cfg!(windows),
            ..prism(&data)
        };

        assert_eq!(prism.instances().unwrap().len(), 2);
        assert_eq!(
            prism.icon_files("ATM10"),
            [format!("{data}/icons2/curseforge_1.jpg")]
        );
        assert_eq!(
            prism.icon_files("Awd"),
            [format!("{instances}/Awd/icon.ico")]
        );
        assert!(prism.icon_files("missing").is_empty());
        assert!(prism.icon_files("../Awd").is_empty());
    }

    #[test]
    fn a_relative_folder_is_below_the_data_folder_without_dot_dot() {
        let tmp = Temp::new("relative");
        let data = format!("{}/PrismLauncher", tmp.0);
        write(
            &format!("{data}/prismlauncher.cfg"),
            "[General]\nInstanceDir=..\\\\shared\\\\instances\n",
        );
        write(
            &format!("{}/shared/instances/One/instance.cfg", tmp.0),
            "[General]\nname=One\n",
        );
        let found = prism(&data).instances().unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].dir, format!("{}/shared/instances/One", tmp.0));
        assert!(!found[0].dir.split('/').any(|p| p == ".."));
    }

    #[test]
    fn a_folder_the_plugin_cannot_see_is_reported() {
        let tmp = Temp::new("unc");
        let data = format!("{}/PrismLauncher", tmp.0);
        write(
            &format!("{data}/prismlauncher.cfg"),
            "[General]\nInstanceDir=\\\\\\\\nas\\\\mc\n",
        );
        let prism = Prism {
            visible: |_| None,
            ..prism(&data)
        };
        assert_eq!(
            prism.instances(),
            Err(ScanError::Unreachable(r"\\nas\mc".into()))
        );
    }

    #[test]
    fn without_a_data_folder_nothing_is_found() {
        let prism = Prism {
            paths: PrismPaths::default(),
            windows: false,
            visible: same,
        };
        assert_eq!(prism.instances(), Err(ScanError::NotFound));
        assert!(prism.launcher().is_none());
        assert!(prism.icon_files("x").is_empty());
    }

    #[test]
    fn absolute_paths_follow_the_platform() {
        assert!(is_absolute("C:\\x", true) && is_absolute("d:/x", true));
        assert!(is_absolute(r"\\server\share", true));
        assert!(!is_absolute("/x", true) && !is_absolute("C:x", true));
        assert!(is_absolute("/home/me", false) && !is_absolute("C:\\x", false));
        assert_eq!(normalize("/host/c/a/./b/../c/"), "/host/c/a/c");
    }

    #[test]
    fn the_flatpak_launcher_and_launch_carry_the_prefix() {
        let prism = Prism {
            paths: PrismPaths {
                data_dir: None,
                command: Some(PrismCommand {
                    program: "flatpak".into(),
                    prefix: vec!["run".into(), "org.prismlauncher.PrismLauncher".into()],
                }),
            },
            windows: false,
            visible: same,
        };
        assert_eq!(
            prism.launcher().unwrap().args.as_deref(),
            Some("run org.prismlauncher.PrismLauncher")
        );
        let instance = Instance {
            id: "My \"Pack\"".into(),
            dir: "/host/x".into(),
            name: "x".into(),
            icon_key: None,
            total_seconds: None,
            last_launch_ms: None,
        };
        let action = prism.play_action(&instance).unwrap();
        assert_eq!(action.target, "flatpak");
        assert_eq!(
            action.args.as_deref(),
            Some(r#"run org.prismlauncher.PrismLauncher --launch "My \"Pack\"""#)
        );
        assert_eq!(action.tracking, TrackingMode::CommandLine);
        assert_eq!(action.tracking_path.as_deref(), Some("/host/x"));
    }
}
