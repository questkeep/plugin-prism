# Prism Launcher plugin for Questkeep

A [Questkeep](https://github.com/questkeep/questkeep) store plugin that lists your
[Prism Launcher](https://prismlauncher.org) (Minecraft) instances as games, one game per instance,
with their icons, running time and last-started date, and starts Prism Launcher from the **Open
launcher** menu. It is written in Rust, compiled to WebAssembly (`wasm32-wasip2`) and runs in
Questkeep's plugin sandbox.

Prism Launcher used to be built into Questkeep. This plugin is that store, moved out: it uses the
same store id (`prism`) and reports the same games, so instances you already imported stay the
same games, with their running time, combined entries and launch profiles.

## Requirements

- Prism Launcher on Windows, Linux (native or Flatpak) or macOS.
- Questkeep 0.8.0 or newer. Up to 0.7.0 Prism Launcher is built into Questkeep, which then refuses
  to load the plugin ("The store id "prism" is already used by another store"), so the registry
  only offers it from 0.8.0 on (`registry/min-app`).

The plugin asks for read-only access to your files and the Windows registry
(`permissions.filesystem` and `permissions.registry`), which Questkeep shows when you install it.
It uses them only to find Prism Launcher (see "Finding Prism Launcher" below) and to read its
settings, instance folders and icons; it has no web access (`http` is empty) and writes nothing.

## Install

- **From the plugin browser:** Questkeep, Settings, Plugins, search for "Prism Launcher", Install.
- **From a zip:** download `prism-<version>.zip` from the
  [releases](https://github.com/questkeep/plugin-prism/releases), then Settings, Plugins,
  "Install from file...".

Then run a library sync. There is nothing to choose: the plugin finds Prism Launcher by itself.
Each instance appears under the name you gave it in Prism.

### Finding Prism Launcher

- **Windows:** the program (`prismlauncher.exe`) from Prism Launcher's entry in the Windows "Apps"
  list, else in `%LOCALAPPDATA%\Programs\PrismLauncher` (the per-user installer's default). The data
  folder is `%APPDATA%\PrismLauncher`, or the program folder itself for a portable install (one with
  a `portable.txt` next to the program).
- **Linux:** a `prismlauncher` program in `/usr/bin`, `/usr/local/bin`, `/bin`,
  `/run/current-system/sw/bin`, `/snap/bin`, `~/.local/bin` or `~/.nix-profile/bin`, with the data
  folder `~/.local/share/PrismLauncher` (or `$XDG_DATA_HOME/PrismLauncher`). Without one, the
  Flatpak (`org.prismlauncher.PrismLauncher`) when its data folder
  `~/.var/app/org.prismlauncher.PrismLauncher/data/PrismLauncher` exists; it is started with
  `flatpak run org.prismlauncher.PrismLauncher`.
- **macOS:** `/Applications/Prism Launcher.app`, with the data folder
  `~/Library/Application Support/PrismLauncher`.
- **Moved folders:** the instances and icons folders you set in Prism (Settings, Launcher,
  Folders: `InstanceDir` and `IconsDir` in `prismlauncher.cfg`) are honoured, relative to the data
  folder unless absolute. A folder on a network share cannot be read by plugins; the sync then says
  so.

When the data folder is found but not the program, the store does not count as installed and is
not synced; once the program is found, everything works.

### What you get

- **Games:** every folder in the instances folder with an `instance.cfg` (folders starting with `.`
  or `_` are skipped). The name is the instance's name in Prism, the playtime and last-played date
  are Prism's own (`totalTimePlayed`, `lastLaunchTime`); Questkeep keeps the larger playtime and the
  later date of its own tracking and Prism's.
- **Play:** `prismlauncher --launch <instance folder>` (through `flatpak run ...` for the Flatpak).
  Prism hands the launch to its running window and exits, and Minecraft runs in Java, so Questkeep
  tracks the session by the Java process that runs in the instance's folder (other Java programs
  and other instances don't count). Needs Questkeep 0.8.0 or newer.
- **Icons:** the instance's own icon: the file its icon key names in Prism's icons folder (`.png`,
  `.jpg`, `.jpeg` or `.ico`), else an `icon.*` file in the instance folder. Prism's built-in icons
  live inside the program and are not available.
- **Open launcher:** the title bar's **Open launcher** menu (the rocket button) starts Prism
  Launcher. Questkeep does not close Prism after playing.

### New Minecraft instance

The menu of the "Add game" button has **New Minecraft instance**: it opens Prism Launcher and, on
Windows, opens Prism's Add Instance dialog for you (Questkeep presses Ctrl+N once Prism's window is
in front, never in another program). Elsewhere press **Ctrl+N** (**Cmd+N** on a Mac) yourself. Questkeep watches for the
new instance for a few minutes and adds it by itself. For the key press the plugin declares
`prismlauncher.exe` as its launcher program, which the install dialog shows.

## How it works

The plugin is the logic of Questkeep's built-in Prism store (`crates/stores/prism` up to Questkeep
0.7.0), re-targeted at the plugin SDK. What changed:

- Paths are paths as the plugin sees them (`/host/c/Users/...` for `C:\Users\...`); Questkeep
  translates them back to real paths for the install folder, the play action and the icons.
- On Linux the built-in store looked for `prismlauncher` on `PATH`; a plugin cannot read
  environment variables, so it looks in the usual program folders listed above instead.
- Install folders are reported with the platform's separators. With a moved instances folder
  (Prism writes `InstanceDir` with forward slashes) the built-in store reported mixed ones on
  Windows (`F:/Minecraft/instances\My Pack`); the plugin reports `F:\Minecraft\instances\My Pack`.
  It is the same folder: Questkeep updates the stored path on the first sync, and the game stays
  the same game.
- `tests/compat.rs` checks the plugin against what the built-in store reported for the folders in
  `tests/fixtures/PrismLauncher` (ids, names, playtime, last played, install folders, play actions,
  icons). The same comparison was run against the built-in store's code itself.

## Development

Needs Rust with the target `wasm32-wasip2` and Node 26 for the scripts; `mise install` sets both up
(see [Setting up as a contributor](#setting-up-as-a-contributor) at the end).

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test                      # parsing, detection and the compatibility tests
npm test                        # release script and packaging tests
./build.ps1                     # or ./build.sh: builds provider.wasm next to plugin.json
node scripts/pack.mjs           # dist/prism-<version>.zip, prints sha256 and size
```

To try it in Questkeep: Settings, Plugins, "Install from folder..." and pick this folder (after
building). Press Reload after every rebuild.

### Developing against a local Questkeep checkout

`Cargo.toml` depends on the SDK at a pinned commit (the v0.8.0 tag once Questkeep 0.8.0 is out):

```toml
questkeep-plugin-sdk = { git = "https://github.com/questkeep/questkeep", rev = "85a3e44201ed61a2339d2448f5fd47e3a13bc537" }
```

To use your own checkout instead, add (to `Cargo.toml`, or a `.cargo/config.toml` that stays
uncommitted):

```toml
[patch."https://github.com/questkeep/questkeep"]
questkeep-plugin-sdk = { path = "../questkeep/crates/questkeep-plugin-sdk" }
```

### Layout

| Path | What |
|---|---|
| `src/lib.rs` | the `Provider`: finding Prism through the SDK, the scan, icons, `launcher()` |
| `src/prism.rs` | `prismlauncher.cfg`, `instance.cfg`, play action, icon files (no SDK calls, tested natively) |
| `src/detect.rs` | where Prism is on each platform (no SDK calls, tested natively) |
| `tests/compat.rs`, `tests/fixtures/` | made-up Prism folders and what the built-in store reported for them |
| `scripts/` | `pack.mjs` (zip), `manifest.mjs` (the host's `plugin.json` rules), `release/` (changesets) |

## Releasing

Every user-visible change adds a changeset (`npm run changeset -- add minor "summary"`). A manual
GitHub Actions run turns them into a version, a tagged commit and a GitHub release with the zip,
and prints the registry entry to paste. See [docs/RELEASING.md](docs/RELEASING.md).

## License

MIT, see [LICENSE](LICENSE). The icons are adapted from the Prism Launcher logo and licensed under
CC BY-SA 4.0; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Credits

The icons are adapted from the Prism Launcher logo
(<https://github.com/PrismLauncher/PrismLauncher>), used to identify the program this plugin works
with. This plugin is not affiliated with or endorsed by the Prism Launcher project.

## Setting up as a contributor

1. **Install [mise](https://mise.jdx.dev)**, which installs the right toolchain:

   Linux and macOS:

   ```bash
   curl https://mise.run | sh
   ```

   macOS with Homebrew: `brew install mise`

   Windows:

   ```powershell
   winget install jdx.mise
   ```

   Then [activate mise in your shell](https://mise.jdx.dev/getting-started.html#activate-mise) and
   open a new terminal.

2. **Run `mise install`** in the repository folder.

3. **Windows only: install the Visual Studio Build Tools** with the C++ workload (needed to
   compile Rust code; mise cannot install it). In an administrator terminal:

   ```powershell
   winget install --id Microsoft.VisualStudio.2022.BuildTools --exact --override "--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
   ```
