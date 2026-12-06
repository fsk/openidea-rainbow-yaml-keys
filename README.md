# Rainbow YAML Keys

Colours YAML mapping keys by how deeply they are nested. Each mapping level uses the next colour in a pastel palette. The plugin does not parse YAML: OpenIDE sends a slice of the editor's syntax tree, and the plugin marks keys in that slice.

This is a community plugin for OpenIDEA 0.1.57 or newer. That release ships plugin API 1.20, including syntax decorations ([pull request 7579](https://github.com/l0ng-ai/openidea/pull/7579), merged). The package is not in the plugin registry yet, so Settings › Plugins does not list it.

## Features

- Colours scalar mapping keys, including quoted keys.
- Uses one colour per mapping depth. The first 15 depths are distinct, then the palette repeats.
- The default palette has 15 pastel colours. No orange.
- The colour count can be 2 through 15. A smaller count uses the first colours only.
- Treats each YAML document on its own.
- Leaves values, comments, anchors, aliases and tags on the normal syntax colour.
- Uses the same foreground colour for the text in view and for sticky header lines.
- Ships a dark hex and a light hex for every colour. Switching theme does not restart the plugin.
- Requires `editor.read` and no other capability. It does not parse YAML, and it does not use the filesystem, the network, or a process.

## Example

```yaml
spring:
  datasource:
    url: localhost
    username: admin
server:
  port: 8080
```

`spring` and `server` are depth 0. `datasource` and `port` are depth 1. `url` and `username` are depth 2. Those are the first, second and third pastel colours. Depth 15 uses the first colour again, and depth 30 does too.

## How depth works

Depth counts `BlockMapping` and `FlowMapping` ancestors of a key, then subtracts one. A key in the root mapping is depth 0. A sequence does not add a level, so keys inside a list of mappings stay at the mapping's depth. The next document starts again at depth 0.

The colour index is `depth % colorCount`, into the first `colorCount` colours. `colorCount` is an integer from 2 to 15. The default is 15. A stored value in that range, including 2–5 from the earlier five-colour setting, is kept. A missing value uses 15.

Only a `Literal` or `QuotedLiteral` that is the first child of a `Key` node is marked. A complex key (`? [a, b]`, `? {x: 1}`, a block scalar used as a key) is left alone. A scalar key nested inside that complex key is still marked. The mark covers the literal, including quotes, and stops before the colon.

If the snapshot is missing an ancestor and the chain does not reach a `Document` or `Stream` node, that key is skipped. A guessed colour would be worse than no colour.

## Configuration

Settings live under **Settings › Plugins › Rainbow YAML Keys**.

| Setting | Key | Type | Default |
| --- | --- | --- | --- |
| Enabled | `enabled` | boolean | `true` |
| Number of colors | `colorCount` | integer | `15` |
| Dark theme colours | `colorsDark` | list of `#RRGGBB` strings | the dark column below |
| Light theme colours | `colorsLight` | list of `#RRGGBB` strings | the light column below |

The form has a text cell for each hex value. It has no colour picker. An empty cell, a missing entry, or a value that is not `#RRGGBB` (or `RRGGBB`) falls back to that slot's default. CSS, `rgb()`, and eight-digit hex are rejected the same way.

There is no reset command. The settings API can read a value and open Settings, and it cannot write one. Clear a cell, or type the default hex, to restore that colour. **Configure Rainbow YAML Keys** still only opens Settings. There is no default shortcut.

`colorCount` and the colour lists are read on every editor refresh. Changing them does not require a restart. The form does not enforce 2–15; the plugin treats a value below 2 as 2 and a value above 15 as 15.

Turning **Enabled** off clears the marks. The next refresh returns an empty list, and OpenIDE removes the previous marks.

### Default palette

| # | Name | Dark | Light |
| --- | --- | --- | --- |
| 1 | Pastel Turquoise | `#80CBC4` | `#23766F` |
| 2 | Pastel Pink | `#F0A6CA` | `#A13C76` |
| 3 | Pastel Pistachio | `#B5D99C` | `#49752C` |
| 4 | Pastel Purple | `#C4A7E7` | `#8053A5` |
| 5 | Pastel Lemon | `#E8DF8A` | `#807018` |
| 6 | Pastel Blue | `#91B9F5` | `#3565A7` |
| 7 | Pastel Red | `#ED929B` | `#B14450` |
| 8 | Pastel Mint | `#A2E4C2` | `#287B56` |
| 9 | Pastel Orchid | `#DDA0DD` | `#964896` |
| 10 | Pastel Olive | `#C5D486` | `#66751D` |
| 11 | Pastel Indigo | `#A0A6E8` | `#5159A4` |
| 12 | Pastel Rose | `#E6B1B9` | `#A45065` |
| 13 | Pastel Cyan | `#9DDEED` | `#24788E` |
| 14 | Pastel Lilac | `#D8C0F0` | `#8156A0` |
| 15 | Pastel Sage | `#A1C4A5` | `#467450` |

Against the Islands editor backgrounds (`#191a1c` dark, `#ffffff` light) every pair is at least 4.5:1 for normal-size text. The approved hex values were not changed. The lowest dark ratio is Pastel Indigo at about 7.56:1. The lowest light ratio is Pastel Lemon at about 4.94:1.

## Installation

OpenIDEA 0.1.56 and older do not load this plugin. OpenIDEA 0.1.57 is the first stable release with plugin API 1.20.

After the registry lists this package, install it from **Settings › Plugins › Available** and search for **Rainbow YAML Keys**. The signed package is [release 0.1.0](https://github.com/fsk/openidea-rainbow-yaml-keys/releases/tag/v0.1.0). The registry pull request is [openidea-plugins#509](https://github.com/l0ng-ai/openidea-plugins/pull/509). Settings › Plugins does not list it until that pull request is merged.

A development build can be linked with `openidea-plugin link` into an OpenIDEA 0.1.57 or newer app. Then **Settings › Plugins › Reload from disk**. The host asks for `editor.read` before it sends a syntax tree.

## Required OpenIDE plugin API

Minimum IDE: OpenIDEA 0.1.57. `engines.openidea = "^1.20"`, world `plugin-syntax-decorations`, provider kind `syntax-decorations`, language id `yaml`.

Build this plugin against the `v0.1.57` SDK. Current OpenIDEA `main` is plugin API 1.21, which has not shipped in a stable release. A component built from that API will not load in OpenIDEA 0.1.57.

The host sends a syntax snapshot only to a plugin that declares `editor.read` and has been granted it. This plugin requires that capability. The permission dialog shows this sentence under the IDE's own description:

> Reads the syntax tree of the open YAML editor so mapping keys can be coloured by depth. It does not read other files, the filesystem, the network, or processes.

Until that grant is allowed, the host does not call the plugin. There is no filesystem, network, or process capability.

Marks use `SyntaxMark::colored`: dark `#rrggbb`, then light `#rrggbb`. The host normalises those colours and drops a pair it cannot parse. `rainbow-1` … `rainbow-5` still work for other plugins. This plugin does not change those theme tokens, Rainbow Brackets, or the global rainbow palette, and it does not send CSS.

## Build from source

The Rust SDK is the OpenIDEA tree at tag `v0.1.57`. Clone it next to this repository:

```text
parent/
  openidea/                         # tag v0.1.57
  openidea-rainbow-yaml-keys/
```

```sh
git clone https://github.com/l0ng-ai/openidea.git ../openidea
git -C ../openidea checkout v0.1.57
```

This repository's `rust-toolchain.toml` selects Rust 1.100.0 and the `wasm32-wasip2` target.

```sh
cargo test
openidea-plugin build
```

`openidea-plugin` is the CLI from OpenIDEA 0.1.57. The release asset is `openidea-plugin-linux-x86_64.gz`. On other platforms:

```sh
cargo install --locked --git https://github.com/l0ng-ai/openidea --tag v0.1.57 --bin openidea-plugin ide-host
```

`openidea-plugin build` compiles `dist/plugin.wasm` and runs `openidea-plugin check`. The check confirms the component and the manifest. It does not show the colours in an editor. Do not install the CLI from `main`; that tree is API 1.21.

## Development

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Unit tests replay Lezer trees from the YAML grammar OpenIDE uses (`@codemirror/lang-yaml` 6.1.3) and the cases in the original `rainbowYamlKeys` tests. The SDK mock covers settings, the configure command and a bad snapshot. The mock has no settings schema, so an unset value uses the same default the schema declares.

Link a development build into OpenIDEA 0.1.57 or newer:

```sh
openidea-plugin link
```

Then **Settings › Plugins › Reload from disk**. Open a `.yaml` or `.yml` file. Helm templates use the language id `helm-template` and are not decorated.

Point `OPENIDEA_PLUGINS_DIR` at the development app's plugins directory when that app keeps its own data directory.

## Known limitations

- OpenIDEA 0.1.56 and older do not include plugin API 1.20, so they will not load the plugin.
- Without an allowed `editor.read` grant the host does not send a snapshot, so no keys are coloured.
- The registry has no listing for this package.
- A command cannot update `enabled`. **Configure Rainbow YAML Keys** opens Settings.
- The settings form has no numeric range control and no colour picker. Out-of-range integers are clamped in the plugin, and a bad hex falls back to that slot's pastel default.
- There is no reset command, because the plugin cannot write its settings.
- The fifteen-colour palette has not been confirmed in a running OpenIDEA 0.1.57 editor. Automated tests cover the marks. They do not paint a window.
- Node names are the Lezer names of OpenIDE's current YAML parser. They are not a contract for every YAML parser.
- A key is skipped when a missing ancestor makes its depth uncertain.
- The diff viewer and notebook cells do not ask syntax decoration providers. That is host behaviour.
- Documents the editor opened above the code-insight size limit are not sent.
- Complex keys, anchors and tags on a key, and text inside block scalars, are not coloured. That matches the original editor behaviour.

## License

Apache License 2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

The depth rules are derived from OpenIDE's `src/editor/core/cm/rainbowYamlKeys.ts` ([pull request 7315](https://github.com/l0ng-ai/openidea/pull/7315), commit `c3aa38a78789a4ad501b4c23f3efc246ddd5dd13`). The decoration API is [pull request 7579](https://github.com/l0ng-ai/openidea/pull/7579), merged and shipped in OpenIDEA 0.1.57.

## Release

Publishing follows the [OpenIDEA plugin registry](https://github.com/l0ng-ai/openidea-plugins). This repository does not publish by itself. There is no signing key in CI, and none should be committed.

1. Install `openidea-plugin` from OpenIDEA 0.1.57, as in **Build from source**.
2. Create a key once, outside the repository: `openidea-plugin keygen fsk.key`. The command prints the public key. Keep `fsk.key` secret.
3. From this directory: `openidea-plugin build`, then `openidea-plugin pack . --key fsk.key --publisher fsk`. That writes `fsk.rainbow-yaml-keys-0.1.0.oiplugin`.
4. Note `shasum -a 256` of that file.
5. Attach the `.oiplugin` to a GitHub release tagged `v0.1.0` on this repository. The asset URL must be the one in `registry/fsk.rainbow-yaml-keys.toml`.
6. Put the public key in `publishers/fsk.toml` and the SHA-256 in `plugins/fsk.rainbow-yaml-keys.toml` in [l0ng-ai/openidea-plugins](https://github.com/l0ng-ai/openidea-plugins). The drafts in `registry/` show the shape. They are not the submission.
7. Open a pull request there. A new publisher and a new plugin are reviewed by a maintainer. CI downloads the release asset, checks the SHA-256, runs `openidea-plugin check` with the latest stable OpenIDEA CLI, and verifies the signature.

After that pull request is merged, the marketplace index updates within the hour. Until then, searching Settings › Plugins will not find Rainbow YAML Keys.

## Related upstream work

- [l0ng-ai/openidea#7315](https://github.com/l0ng-ai/openidea/pull/7315) — original Rainbow YAML Keys implementation in the editor.
- [l0ng-ai/openidea#7579](https://github.com/l0ng-ai/openidea/pull/7579) — syntax-aware editor decoration provider API used here.
