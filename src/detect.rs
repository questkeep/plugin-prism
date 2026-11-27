//! Finding Prism Launcher: the program and the data folder, per platform, like Questkeep's former
//! built-in Prism store. No SDK calls here: the caller hands in the uninstall entries and the
//! known folders (paths as the plugin sees them), so this is tested natively against real folders.
//!
//! - **Windows:** the program from Prism's entry in the "Apps" list (key `PrismLauncher` or name
//!   `Prism Launcher`, its install location), else the per-user default
//!   `%LOCALAPPDATA%\Programs\PrismLauncher`. A `portable.txt` next to the program makes its folder
//!   the data folder; otherwise it is `%APPDATA%\PrismLauncher`.
//! - **Linux and macOS:** a `prismlauncher` program (the built-in store looked on `PATH`, which a
//!   plugin cannot read, so the usual program folders are tried) with the native data folder
//!   (`~/.local/share/PrismLauncher`, `~/Library/Application Support/PrismLauncher`); else the
//!   Flatpak (`flatpak run org.prismlauncher.PrismLauncher`) with its data folder; else the native
//!   data folder alone (games listed, no launching).

use std::path::Path;

use questkeep_plugin_sdk::registry::UninstallEntry;

use crate::prism::{PrismCommand, PrismPaths};

/// The program on Windows.
pub const WINDOWS_EXE: &str = "prismlauncher.exe";
/// The program elsewhere.
pub const UNIX_EXE: &str = "prismlauncher";
pub const FLATPAK_ID: &str = "org.prismlauncher.PrismLauncher";
/// Program folders tried instead of `PATH` (below the file system root as the plugin sees it).
pub const UNIX_BIN_DIRS: [&str; 5] = [
    "/usr/bin",
    "/usr/local/bin",
    "/bin",
    "/run/current-system/sw/bin",
    "/snap/bin",
];
/// The app bundle's program on macOS.
pub const MACOS_APP: &str = "/Applications/Prism Launcher.app/Contents/MacOS/prismlauncher";

fn is_file(path: &String) -> bool {
    Path::new(path).is_file()
}

fn is_dir(path: &String) -> bool {
    Path::new(path).is_dir()
}

/// The install location (a path of this PC) of Prism's "Apps" entry: the first entry that is
/// Prism's, like the built-in store.
pub fn install_location(entries: &[UninstallEntry]) -> Option<String> {
    entries
        .iter()
        .find(|e| e.key == "PrismLauncher" || e.display_name.as_deref() == Some("Prism Launcher"))
        .and_then(|e| e.install_location.clone())
}

/// Windows. `install_dir`: the "Apps" entry's install location as the plugin sees it.
pub fn windows(
    install_dir: Option<&str>,
    local_app_data: Option<&str>,
    app_data: Option<&str>,
) -> PrismPaths {
    let exe = install_dir
        .map(|dir| format!("{}/{WINDOWS_EXE}", dir.trim_end_matches('/')))
        .filter(is_file)
        .or_else(|| {
            local_app_data
                .map(|dir| format!("{dir}/Programs/PrismLauncher/{WINDOWS_EXE}"))
                .filter(is_file)
        });
    let mut data_dir = None;
    let mut command = None;
    if let Some(exe) = exe {
        // A portable install keeps its data next to the program.
        let dir = exe.rsplit_once('/').map(|(dir, _)| dir.to_string());
        if let Some(dir) = dir.filter(|d| Path::new(d).join("portable.txt").is_file()) {
            data_dir = Some(dir);
        }
        command = Some(PrismCommand {
            program: exe,
            prefix: Vec::new(),
        });
    }
    let data_dir = data_dir.or_else(|| app_data.map(|d| format!("{d}/PrismLauncher")));
    PrismPaths {
        data_dir: data_dir.filter(is_dir),
        command,
    }
}

/// Linux and macOS. `root` is the file system root as the plugin sees it (`/host`), `home` and
/// `data` the known folders.
pub fn unix(root: &str, home: Option<&str>, data: Option<&str>, macos: bool) -> PrismPaths {
    let flatpak = home.map(|h| format!("{h}/.var/app/{FLATPAK_ID}/data/PrismLauncher"));
    let native = data.map(|d| format!("{d}/PrismLauncher"));
    let mut bins: Vec<String> = UNIX_BIN_DIRS
        .iter()
        .map(|dir| format!("{root}{dir}/{UNIX_EXE}"))
        .collect();
    if let Some(home) = home {
        bins.push(format!("{home}/.local/bin/{UNIX_EXE}"));
        bins.push(format!("{home}/.nix-profile/bin/{UNIX_EXE}"));
    }
    if macos {
        bins.push(format!("{root}{MACOS_APP}"));
    }
    let program = bins.into_iter().find(is_file);
    let (data_dir, command) = if let Some(program) = program {
        (
            native.filter(is_dir),
            Some(PrismCommand {
                program,
                prefix: Vec::new(),
            }),
        )
    } else if let Some(dir) = flatpak.filter(is_dir) {
        (
            Some(dir),
            Some(PrismCommand {
                program: "flatpak".into(),
                prefix: vec!["run".into(), FLATPAK_ID.into()],
            }),
        )
    } else {
        (native.filter(is_dir), None)
    };
    PrismPaths {
        data_dir: data_dir.filter(is_dir),
        command,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    struct Temp(String);

    impl Temp {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("prism-detect-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Self(dir.to_string_lossy().replace('\\', "/"))
        }

        fn file(&self, rel: &str) -> String {
            let path = format!("{}/{rel}", self.0);
            fs::create_dir_all(Path::new(&path).parent().unwrap()).unwrap();
            fs::write(&path, "").unwrap();
            path
        }

        fn dir(&self, rel: &str) -> String {
            let path = format!("{}/{rel}", self.0);
            fs::create_dir_all(&path).unwrap();
            path
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn entry(key: &str, name: &str, location: Option<&str>) -> UninstallEntry {
        UninstallEntry {
            key: key.into(),
            display_name: Some(name.into()),
            install_location: location.map(str::to_string),
            ..UninstallEntry::default()
        }
    }

    #[test]
    fn the_apps_entry_is_found_by_key_or_name() {
        let entries = [
            entry("Other", "Other", Some("C:\\Other")),
            entry("{guid}", "Prism Launcher", Some("D:\\Prism")),
        ];
        assert_eq!(install_location(&entries).as_deref(), Some("D:\\Prism"));
        let entries = [entry("PrismLauncher", "Prism Launcher 9", None)];
        assert_eq!(install_location(&entries), None);
        assert_eq!(install_location(&[]), None);
    }

    #[test]
    fn windows_installed_with_roaming_data() {
        let t = Temp::new("win");
        let exe = t.file("Prism/prismlauncher.exe");
        let roaming = t.dir("Roaming");
        let data = t.dir("Roaming/PrismLauncher");
        let found = windows(Some(&format!("{}/Prism/", t.0)), None, Some(&roaming));
        assert_eq!(found.data_dir.as_deref(), Some(data.as_str()));
        let command = found.command.unwrap();
        assert_eq!(command.program, exe);
        assert!(command.prefix.is_empty());
    }

    #[test]
    fn windows_portable_and_default_program_folder() {
        let t = Temp::new("portable");
        let local = t.dir("Local");
        let exe = t.file("Local/Programs/PrismLauncher/prismlauncher.exe");
        t.file("Local/Programs/PrismLauncher/portable.txt");
        t.dir("Roaming/PrismLauncher");
        let found = windows(
            Some(&format!("{}/missing", t.0)),
            Some(&local),
            Some(&format!("{}/Roaming", t.0)),
        );
        assert_eq!(
            found.data_dir,
            Some(format!("{local}/Programs/PrismLauncher"))
        );
        assert_eq!(found.command.unwrap().program, exe);
    }

    #[test]
    fn windows_data_without_the_program() {
        let t = Temp::new("dataonly");
        let roaming = t.dir("Roaming");
        t.dir("Roaming/PrismLauncher");
        let found = windows(None, None, Some(&roaming));
        assert!(found.data_dir.is_some() && found.command.is_none());
        assert_eq!(windows(None, None, Some(&t.0)), PrismPaths::default());
    }

    #[test]
    fn unix_program_flatpak_or_data_only() {
        let t = Temp::new("unix");
        let home = t.dir("home/me");
        let data = t.dir("home/me/.local/share");
        let native = t.dir("home/me/.local/share/PrismLauncher");
        let flatpak = t.dir("home/me/.var/app/org.prismlauncher.PrismLauncher/data/PrismLauncher");

        // Only the Flatpak: run through flatpak with its data folder.
        let found = unix(&t.0, Some(&home), Some(&data), false);
        assert_eq!(found.data_dir.as_deref(), Some(flatpak.as_str()));
        let command = found.command.unwrap();
        assert_eq!(command.program, "flatpak");
        assert_eq!(command.prefix, ["run", "org.prismlauncher.PrismLauncher"]);

        // A native program wins, with the native data folder.
        let program = t.file("usr/bin/prismlauncher");
        let found = unix(&t.0, Some(&home), Some(&data), false);
        assert_eq!(found.data_dir.as_deref(), Some(native.as_str()));
        assert_eq!(found.command.unwrap().program, program);

        // Nothing but the native data folder.
        let t2 = Temp::new("unix-data");
        let data2 = t2.dir("share");
        let native2 = t2.dir("share/PrismLauncher");
        let found = unix(&t2.0, None, Some(&data2), true);
        assert_eq!(found.data_dir.as_deref(), Some(native2.as_str()));
        assert!(found.command.is_none());
    }

    #[test]
    fn macos_app_bundle() {
        let t = Temp::new("mac");
        let app = t.file("Applications/Prism Launcher.app/Contents/MacOS/prismlauncher");
        assert_eq!(unix(&t.0, None, None, true).command.unwrap().program, app);
        assert!(unix(&t.0, None, None, false).command.is_none());
    }
}
