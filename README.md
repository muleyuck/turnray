<h1 align="center">
  <img src="crates/tray-app/assets/app-icon.svg" alt="" width="64" align="center">
  turnray
</h1>

<p align="center">
  <b>See whose turn it is — your AI agents' status, right in the macOS menu bar.</b>
</p>

<p align="center">
  <img src="docs/images/overview.png" alt="turnray in the menu bar with its panel open" width="320">
</p>

turnray watches the AI agents running under herdr, kitty or Rex, and Claude Code and Codex
sessions anywhere through a plugin, and tells you, from the menu bar, which ones are
waiting for you — without changing your terminal layout. The name is *turn*
(your turn) + *tray*.

## Features

- **At-a-glance status** — the menu bar shows how many agents are in each status, most
  urgent first
- **Agent list** — click the icon for every agent with its workspace and title, grouped by
  status
- **Your priority** — reorder the statuses to decide which one the menu bar puts first
- **Live** — updates every second; herdr, kitty or Rex not running just adds nothing
- **Works with or without herdr** — Claude Code and Codex show up from kitty and Rex
  without a plugin, and from any other terminal through one

## Requirements

- macOS
- At least one place to read agents from:

| Source             | Shows                                | Needs                                                | Details                            |
| ------------------ | ------------------------------------ | ---------------------------------------------------- | ---------------------------------- |
| herdr              | every agent herdr reports            | herdr, running                                       | [herdr](docs/herdr.md)             |
| kitty              | Claude Code and Codex                | kitty 0.50.0 or later, with remote control turned on | [kitty](docs/kitty.md)             |
| Rex                | Claude Code and Codex                | Rex, running                                         | [Rex](docs/rex.md)                 |
| Claude Code plugin | Claude Code sessions in any terminal | [the plugin](#claude-code-plugin)                    | [Claude Code](docs/claude-code.md) |
| Codex plugin       | Codex sessions in any terminal       | [the plugin](#codex-plugin)                          | [Codex](docs/codex.md)             |

## Install

### Homebrew

```sh
brew install --cask muleyuck/tap/turnray
```

### Manual

1. Download `turnray-<version>.zip` from
   [Releases](https://github.com/muleyuck/turnray/releases) and unzip it
2. Move `turnray.app` to `/Applications`
3. Clear the quarantine flag. The app is ad-hoc signed, not notarized, so Gatekeeper
   blocks it otherwise:

   ```sh
   xattr -dr com.apple.quarantine /Applications/turnray.app
   ```

To start turnray at login, check **Launch at login** in the panel's [settings](#settings).
On macOS 12 and earlier, add it in **System Settings > General > Login Items** instead.

### Claude Code plugin

To show Claude Code sessions that don't run under herdr, kitty or Rex, install the plugin
after turnray itself:

```sh
claude plugin marketplace add muleyuck/turnray
claude plugin install turnray@turnray
```

- `turnray.app` must be in `/Applications` or `~/Applications`, and built by a version
  that includes this feature. Otherwise the plugin finds nothing and does nothing

See [Claude Code plugin](docs/claude-code.md) for updating and removing it, and for how
exact the status is.

### Codex plugin

To show Codex sessions that don't run under herdr, kitty or Rex, install the plugin after
turnray itself:

```sh
codex plugin marketplace add muleyuck/turnray
codex plugin add turnray@turnray
```

You can also add it from the CLI's `/plugins`.

- After installing, and after every plugin update, approve the plugin's hooks in `/hooks`.
  Until you do, Codex doesn't run them
- `turnray.app` must be in `/Applications` or `~/Applications`, and built by a version
  that includes this feature. Otherwise the plugin finds nothing and does nothing

See [Codex plugin](docs/codex.md) for updating and removing it, and for how exact the
status is.

## Usage

### The menu bar

Each agent is in one of five statuses, shown as a badge in front of the app's mark, with
the count of agents in that status right next to it:

| Status      | Badge                       | Meaning                               |
| ----------- | --------------------------- | ------------------------------------- |
| **blocked** | speech bubble with a bang   | waiting for your reply                |
| **done**    | check                       | finished its turn                     |
| **idle**    | clock                       | waiting for its next turn             |
| **working** | progress ring               | at work, nothing for you to do yet    |
| **unknown** | question mark               | herdr itself can't tell               |

Two other icons have no count:

- **The app's mark alone** — no agents
- **A warning triangle** — turnray itself failed to fetch; the panel says why

Choose between two styles in the panel's settings:

| Style      | Shows                                                           |
| ---------- | --------------------------------------------------------------- |
| **Simple** | the most urgent status's badge and its count only               |
| **Full**   | every status that has an agent, each as badge + count, in order |

| Simple | Full |
| :----: | :--: |
| <img src="docs/images/style-simple.png" alt="Simple style" height="44"> | <img src="docs/images/style-full.png" alt="Full style" height="44"> |

### The panel

Click the icon (either button) to open a panel listing every agent — agent, workspace and
title — grouped by status in priority order, each group headed by its badge and count.

- The list is display-only and keeps updating while it is open
- A click elsewhere, <kbd>Esc</kbd> or another click on the icon closes it
- **Quit** is at the bottom of the panel

### Settings

Press ⚙ at the bottom of the panel to pick the style, reorder the priority, start turnray
at login or find the log, `~/Library/Logs/turnray/turnray.log`. See
[Settings and log](docs/settings.md) for the details.

## Development

```sh
cargo build --release
./target/release/turnray

make test   # cargo check / test / clippy / fmt
make icons  # re-render assets/*.svg to the embedded PNGs (needs: brew install resvg)
```

Launched from a terminal, the log also goes to stderr, and `RUST_LOG` sets its level:

```sh
RUST_LOG=debug ./target/release/turnray
```

See [AGENTS.md](AGENTS.md) for the code layout and conventions.
