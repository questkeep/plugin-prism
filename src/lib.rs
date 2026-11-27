//! Questkeep store plugin for Prism Launcher (<https://prismlauncher.org>): every Minecraft
//! instance is a game.
//!
//! This is Questkeep's former built-in Prism store as a plugin. It keeps the store id `prism` and
//! reports the same game ids (the instance folder names), names, playtime and play actions, so
//! games imported by the built-in store stay the same games.
//!
//! The reading of Prism's files lives in [`prism`] and the search for Prism in [`detect`] (both
//! unit-tested natively); this file is the `Provider` that wires them to what the SDK offers. The
//! plugin finds Prism by itself (`permissions.filesystem` and `permissions.registry` in
//! `plugin.json`). Paths it reports are paths below `/host`, which Questkeep translates to the
//! real paths on this PC.
//!
//! "New Minecraft instance" in the Add game menu opens Prism's window (the launcher with
//! `--show-window`) and Questkeep presses Prism's Add Instance shortcut (Ctrl+N) once that window is
//! in front, like the built-in store did (Windows; `prismlauncher.exe` is declared in
//! `permissions.launcher.processNames` for it).
#![cfg_attr(test, allow(clippy::unwrap_used))]

pub mod detect;
pub mod prism;

use std::cell::RefCell;

use questkeep_plugin_sdk::model::{AddGameOption, ImportedGame, LauncherKeys, PlayAction};
use questkeep_plugin_sdk::{
    HOST_ROOT, ImageCandidate, Platform, Provider, ProviderError, export_provider, host_path,
    known_folder, log, platform, registry,
};

use prism::{Prism, PrismPaths, ScanError};

/// The store id of the built-in store this plugin replaces: games are stored with it, so it
/// never changes. It is also the plugin's id (`plugin.json`).
pub const ID: &str = "prism";
const NAME: &str = "Prism Launcher";
/// The id of the "New Minecraft instance" add-game option (the built-in store's id).
const NEW_INSTANCE: &str = "new-instance";
/// The store's logo: a monochrome SVG drawn with `currentColor` (see THIRD_PARTY_NOTICES.md).
const ICON: &str = include_str!("../store-icon.svg");

/// Looks for Prism in the usual places for this platform.
fn find() -> Prism {
    let windows = platform() == Platform::Windows;
    let paths = if windows {
        let install_dir = match registry::uninstall_entries() {
            Ok(entries) => detect::install_location(&entries).and_then(|d| host_path(&d)),
            Err(err) => {
                log::warn(format!("could not read the Apps list: {err}"));
                None
            }
        };
        detect::windows(
            install_dir.as_deref(),
            known_folder("local-app-data").as_deref(),
            known_folder("app-data").as_deref(),
        )
    } else {
        detect::unix(
            HOST_ROOT,
            known_folder("home").as_deref(),
            known_folder("data").as_deref(),
            platform() == Platform::MacOs,
        )
    };
    Prism {
        paths,
        windows,
        visible: host_path,
    }
}

#[derive(Default)]
struct PrismStore {
    /// Prism, found once: `configure`, which Questkeep calls before every scan, looks again.
    found: RefCell<Option<Prism>>,
}

impl PrismStore {
    fn prism(&self) -> Prism {
        self.found.borrow_mut().get_or_insert_with(find).clone()
    }

    fn paths(&self) -> PrismPaths {
        self.prism().paths
    }
}

impl Provider for PrismStore {
    fn id(&self) -> String {
        ID.into()
    }

    fn name(&self) -> String {
        NAME.into()
    }

    fn icon_svg(&self) -> String {
        ICON.into()
    }

    /// Looks for Prism again (it may have been installed or moved since the last sync).
    fn configure(&self, _config: &serde_json::Value) {
        *self.found.borrow_mut() = None;
    }

    fn can_scan(&self) -> bool {
        self.paths().data_dir.is_some()
    }

    /// Starts Prism itself (with the Flatpak prefix, if any), when the program was found. Like the
    /// built-in store, the store counts as installed only then (the trait's default).
    fn launcher(&self) -> Option<PlayAction> {
        self.prism().launcher()
    }

    /// "New Minecraft instance": Questkeep opens Prism's window (the launcher above with
    /// `--show-window`), presses Mod+N (Add Instance: Ctrl+N, Cmd+N on a Mac) once Prism's main
    /// window ("Prism Launcher <version>") is in front, then imports the instance the user creates.
    fn add_game_options(&self) -> Vec<AddGameOption> {
        vec![
            AddGameOption::new(NEW_INSTANCE, "New Minecraft instance").opening_launcher_with_keys(
                "--show-window",
                LauncherKeys::new("prismlauncher.exe", "Prism Launcher").press("Mod+N"),
            ),
        ]
    }

    fn scan_installed(&self) -> Result<Vec<ImportedGame>, ProviderError> {
        let prism = self.prism();
        let instances = prism.instances().map_err(|err| match err {
            ScanError::NotFound => ProviderError::NotFound("Prism Launcher was not found".into()),
            ScanError::Unreachable(setting) => ProviderError::NotFound(format!(
                "Prism Launcher keeps its instances in {setting}, which Questkeep cannot read \
                 (only folders on this PC's drives are readable)."
            )),
            ScanError::Io(root, err) => ProviderError::NotFound(format!(
                "Could not read the Prism Launcher instances in {root}: {err}"
            )),
        })?;
        let games: Vec<ImportedGame> = instances.iter().map(|i| prism.to_game(i)).collect();
        log::info(format!("found {} Prism Launcher instances", games.len()));
        Ok(games)
    }

    /// The instance's own icon (paths below `/host`, which Questkeep reads for the icon).
    fn icon_candidates(&self, source_game_id: &str) -> Vec<ImageCandidate> {
        self.prism()
            .icon_files(source_game_id)
            .into_iter()
            .map(ImageCandidate::File)
            .collect()
    }
}

export_provider!(PrismStore);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes_itself_with_the_built_in_store_id() {
        let store = PrismStore::default();
        assert_eq!(store.id(), "prism");
        assert_eq!(store.name(), "Prism Launcher");
        assert!(store.icon_svg().starts_with("<svg"));
        assert!(store.icon_svg().contains("currentColor"));
        assert!(!store.has_account());
        let options = store.add_game_options();
        assert_eq!(options.len(), 1);
        assert_eq!(options[0].id, "new-instance", "the built-in store's id");
        let questkeep_plugin_sdk::model::AddGameTarget::Launcher { args, keys } = &options[0].opens
        else {
            panic!("opens the launcher");
        };
        assert_eq!(args, "--show-window");
        let keys = keys.as_ref().unwrap();
        assert_eq!(keys.process, "prismlauncher.exe", "declared in plugin.json");
        use questkeep_plugin_sdk::model::KeyPlatform;
        for platform in [KeyPlatform::Windows, KeyPlatform::Linux, KeyPlatform::MacOs] {
            assert_eq!(
                keys.parsed(platform).unwrap().len(),
                1,
                "valid on {platform:?}"
            );
        }
        assert!(store.launcher_process().is_none());
    }

    #[test]
    fn natively_prism_is_not_found() {
        // Native tests see no known folders.
        let store = PrismStore::default();
        assert!(!store.can_scan());
        assert!(!store.is_installed());
        assert!(matches!(
            store.scan_installed(),
            Err(ProviderError::NotFound(_))
        ));
        assert!(store.icon_candidates("x").is_empty());
        assert!(store.found.borrow().is_some());
        store.configure(&serde_json::Value::Null);
        assert!(store.found.borrow().is_none());
    }
}
