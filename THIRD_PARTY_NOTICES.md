# Third-party notices

## Prism Launcher logo

The Prism Launcher logos are from the Prism Launcher project
(<https://github.com/PrismLauncher/PrismLauncher>, `program_info/`), licensed under CC BY-SA 4.0
(<https://creativecommons.org/licenses/by-sa/4.0/>):

- `icon.svg` is `program_info/org.prismlauncher.PrismLauncher.svg`, unchanged.
- `store-icon.svg` is the icon part of `program_info/prismlauncher-monochrome.Source.svg`. Changes:
  the shades of grey became one color (`currentColor`, so it follows Questkeep's theme) at
  different opacities, the cube's top face is left open, and the wordmark and the file's
  Inkscape data were removed.

Both files are under CC BY-SA 4.0, not the MIT license of the rest of this repository. They are used
only to identify the program this plugin works with. This plugin is not affiliated with or endorsed
by the Prism Launcher project.

## Questkeep

This plugin started from the [Questkeep plugin template](https://github.com/questkeep/plugin-template)
(MIT). The store's logic is Questkeep's former built-in Prism store (`crates/stores/prism`), and the
packaging and release tooling (`scripts/`, the workflows, `docs/RELEASING.md`) comes from the
template and the BSManager plugin (<https://github.com/questkeep/plugin-bsmanager>); all of it is
MIT-licensed material from the Questkeep project (<https://github.com/questkeep/questkeep>), reused
with its license. `questkeep-plugin-sdk` is a dependency (fetched from the Questkeep repository at
build time, not copied).
