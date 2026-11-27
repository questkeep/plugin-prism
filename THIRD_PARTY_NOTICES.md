# Third-party notices

## Prism Launcher logo

`store-icon.svg` is the Prism Launcher logo as adapted for Questkeep's former built-in Prism store
(`crates/stores/prism/icon.svg` in <https://github.com/questkeep/questkeep>). It is adapted from
the Prism Launcher logo (<https://github.com/PrismLauncher/PrismLauncher>, `program_info/`),
licensed under CC BY-SA 4.0 (<https://creativecommons.org/licenses/by-sa/4.0/>). Changes: the
colored facets were redrawn in one color with varying opacity and the inner cube was cut out.
`icon.svg` is the same drawing in white on a green square. Both adapted files are under the same
license (CC BY-SA 4.0), not the MIT license of the rest of this repository. They are used only to
identify the program this plugin works with. This plugin is not affiliated with or endorsed by the
Prism Launcher project.

## Questkeep

This plugin started from the [Questkeep plugin template](https://github.com/questkeep/plugin-template)
(MIT). The store's logic is Questkeep's former built-in Prism store (`crates/stores/prism`), and the
packaging and release tooling (`scripts/`, the workflows, `docs/RELEASING.md`) comes from the
template and the BSManager plugin (<https://github.com/questkeep/plugin-bsmanager>); all of it is
MIT-licensed material from the Questkeep project (<https://github.com/questkeep/questkeep>), reused
with its license. `questkeep-plugin-sdk` is a dependency (fetched from the Questkeep repository at
build time, not copied).
