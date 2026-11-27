//! The plugin must report what Questkeep's former built-in Prism store reported for the same
//! folders, or games imported by the built-in store would turn into new games (and lose their
//! playtime, combines and launch profiles). The expected values below are what the built-in store
//! (`crates/stores/prism` in Questkeep 0.7.0) returns for `tests/fixtures/PrismLauncher`.
#![allow(clippy::unwrap_used)]

use provider::prism::{Prism, PrismCommand, PrismPaths};
use questkeep_plugin_sdk::model::TrackingMode;

fn fixtures() -> String {
    format!(
        "{}/tests/fixtures/PrismLauncher",
        env!("CARGO_MANIFEST_DIR").replace('\\', "/")
    )
}

fn prism(windows: bool) -> Prism {
    Prism {
        paths: PrismPaths {
            data_dir: Some(fixtures()),
            command: Some(PrismCommand {
                program: "/host/c/Prism/prismlauncher.exe".into(),
                prefix: Vec::new(),
            }),
        },
        windows,
        visible: |p| Some(p.replace('\\', "/")),
    }
}

#[test]
fn ids_names_and_playtime_match_the_built_in_store() {
    let prism = prism(true);
    let games: Vec<_> = prism
        .instances()
        .unwrap()
        .iter()
        .map(|i| prism.to_game(i))
        .collect();
    let seen: Vec<(&str, &str, Option<u64>, Option<i64>)> = games
        .iter()
        .map(|g| {
            (
                g.source_game_id.as_str(),
                g.name.as_str(),
                g.playtime_seconds,
                g.last_played.map(|t| t.timestamp_millis()),
            )
        })
        .collect();
    assert_eq!(
        seen,
        [
            ("ATM10", "All the Mods 10", Some(59), None),
            ("bare", "bare", None, None),
            (
                "FTB StoneBlock 4",
                "FTB StoneBlock 4",
                Some(364_124),
                Some(1_768_417_817_735)
            ),
            ("1.21.4 (2)", "Vanilla \"1.21.4\"", None, None),
            (
                "Über Pack",
                "Über Pack",
                Some(7200),
                Some(1_700_000_000_000)
            ),
        ]
    );
    for game in &games {
        assert!(game.installed);
        assert_eq!(game.app, None);
        assert_eq!(
            game.install_dir.as_deref(),
            Some(format!("{}/instances/{}", fixtures(), game.source_game_id).as_str())
        );
    }
}

#[test]
fn play_actions_match_the_built_in_store() {
    let prism = prism(true);
    let instances = prism.instances().unwrap();
    let args: Vec<_> = instances
        .iter()
        .map(|i| prism.play_action(i).unwrap().args.unwrap())
        .collect();
    assert_eq!(
        args,
        [
            "--launch ATM10",
            "--launch bare",
            "--launch \"FTB StoneBlock 4\"",
            "--launch \"1.21.4 (2)\"",
            "--launch \"Über Pack\"",
        ]
    );
    let action = prism.play_action(&instances[0]).unwrap();
    assert_eq!(action.target, "/host/c/Prism/prismlauncher.exe");
    assert_eq!(action.working_dir, None);
    assert_eq!(action.tracking, TrackingMode::Name);
    assert_eq!(action.tracking_path.as_deref(), Some("javaw.exe"));
    let linux = self::prism(false);
    assert_eq!(
        linux
            .play_action(&instances[0])
            .unwrap()
            .tracking_path
            .as_deref(),
        Some("java")
    );
    let launcher = prism.launcher().unwrap();
    assert_eq!(launcher.target, "/host/c/Prism/prismlauncher.exe");
    assert_eq!(launcher.args, None);
}

#[test]
fn icons_come_from_the_icons_folder_or_the_instance() {
    let prism = prism(true);
    assert_eq!(
        prism.icon_files("FTB StoneBlock 4"),
        [format!("{}/icons/curseforge_ftb.png", fixtures())]
    );
    assert_eq!(
        prism.icon_files("Über Pack"),
        [format!("{}/instances/Über Pack/icon.jpg", fixtures())]
    );
    // `iconKey=default` is one of Prism's built-in icons.
    assert!(prism.icon_files("ATM10").is_empty());
    assert!(prism.icon_files(".hidden").is_empty());
}
