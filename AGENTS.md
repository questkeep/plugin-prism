# AGENTS.md

Guide for humans and coding agents working on the Questkeep plugin Prism Launcher (`prism`).

## Commands

| Task | Command |
|---|---|
| Format check / clippy / tests | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` |
| Build `provider.wasm` (needs `rustup target add wasm32-wasip2`) | `npm run build`, `./build.sh` or `./build.ps1` |
| Script tests (release tooling, zip, manifest rules) | `npm test` |
| Pack `dist/prism-<version>.zip` (checks `plugin.json`, prints sha256 and size) | `node scripts/pack.mjs` |
| Add a changeset (every user-visible PR) | `npm run changeset -- add <major\|minor\|patch> "summary"` |
| Version, pending changesets, next version | `npm run changeset -- status` |

CI (`.github/workflows/ci.yml`) and the release build run on `ubuntu-latest`.
Locally on Windows run cargo from PowerShell or cmd, not Git Bash (its `link` shadows MSVC's
`link.exe`); `build.ps1` is the Windows convenience script next to `build.sh`.
Never invoke `python` in scripts: on stock Windows it is a Microsoft Store stub that hangs.

## Layout

- `src/lib.rs`: the `Provider` (finding Prism through the SDK: `known_folder`, the "Apps" list;
  the scan, icons, `launcher()`).
- `src/prism.rs`: reading `prismlauncher.cfg` (`InstanceDir`, `IconsDir`) and the instances'
  `instance.cfg`, the play action, icon files; no SDK calls, tested natively.
- `src/detect.rs`: where Prism is on Windows, Linux and macOS (program, data folder, portable
  install, Flatpak); pure logic over the paths the SDK gives, tested natively against temp folders.
- `tests/compat.rs` with `tests/fixtures/PrismLauncher`: what the former built-in store reported for
  these folders; the plugin must report exactly that (see Conventions).
- `plugin.json`: manifest and permissions (`filesystem: "read"`, `registry: "read"`, no web access; `launcher.processNames: ["prismlauncher.exe"]` for the Ctrl+N of "New Minecraft instance").
  `scripts/manifest.mjs` checks it with the plugin host's rules. `icon.svg`: the plugin's icon
  (Settings > Plugins and the registry listing); `store-icon.svg`: the one-colour (`currentColor`)
  version compiled in as `icon_svg()`. Both derive from the Prism Launcher logo (CC BY-SA 4.0, see
  `THIRD_PARTY_NOTICES.md`).
- `Cargo.toml`: the SDK is a git dependency pinned to a Questkeep release tag (how to bump it, and
  how to build against a local Questkeep checkout, is explained there).
- `registry/meta.json` and `registry/min-app`: the registry listing and the lowest Questkeep
  version that runs the plugin. `scripts/`: `pack.mjs`, `manifest.mjs`, `zip.mjs`, `release/`
  (changesets, registry entry). `docs/RELEASING.md` describes the release.

## Conventions

- **Compatibility with the built-in store.** Questkeep had Prism as a built-in store with the store
  id `prism`; this plugin replaces it. Users' games are stored under that id and the instance
  folder name (`source_game_id`). Never change the store id, the game ids, the names, how playtime
  and last-played are read, or the play action (`--launch <folder name>`, quoted like the built-in
  store): a change turns existing games into new ones and loses their playtime, combines and
  launch profiles. `tests/compat.rs` guards this. How a session is tracked is not part of that and
  may change: it is `TrackingMode::CommandLine` on the instance folder, where Prism starts Java
  (by name, `javaw.exe` counted any Java program).
- Paths reported to Questkeep are paths below `/host` (`/host/c/Users/...`), never with a `..` part
  (it is not translated). Paths read from Prism's settings go through `host_path`.
- **Toolchain pins:** `mise.toml` pins exact versions; `.github/workflows/update-toolchain.yml` (calls
  `questkeep/workflows`) lists every pinned tool in its `tools` input with a version label. **When you
  add or remove a tool in `mise.toml`, update that list in the same change.**
- No `unwrap()`/`expect()` outside tests.
- Conventional Commits. Every user-visible change adds a changeset; docs/CI-only changes do not.
- The plugin `id` never changes. The plugin needs Questkeep 0.8.0 (`registry/min-app`): up to
  0.7.0 Prism is built in and the plugin would not load.
- Declare the minimum permissions: no web hosts. See
  [PLUGINS.md](https://github.com/questkeep/questkeep/blob/main/docs/PLUGINS.md) and the wiki's
  [Plugin Manifest Reference](https://github.com/questkeep/questkeep/wiki/Plugin-Manifest-Reference).
- Never commit `provider.wasm`, `dist/` or `target/`: they are build output.
