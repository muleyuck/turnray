# Codex plugin

See the [README](../README.md#codex-plugin) for how to install it.

## Update and remove

- Update with `codex plugin marketplace upgrade`, then approve the hooks again
- Remove it with `codex plugin remove turnray@turnray`. Deleting the app leaves the
  plugin installed, but it does nothing without the app

## How exact the status is

The plugin's hooks report each Codex session's events to turnray, which turns them into a
status. This is an approximation:

- A session's card appears at its first prompt, not when Codex starts or after `/clear`:
  Codex sends no event before that
- **done** and **idle** are not told apart: a session stays done until its next prompt,
  whether or not you have seen it
- After `/new`, the old session's card stays done until its end event arrives or its
  process exits
- Denying a permission or pressing <kbd>Esc</kbd> returns the session to **idle**, so no
  status is left behind
- With `approvals_reviewer = "auto_review"`, the session shows **blocked** while the
  automatic review decides, though Codex shows no prompt
- By default Codex runs its sessions in a shared background server, so turnray cannot see
  when you quit: the card stays until Codex ends the session, when you next start Codex
  or 30 minutes later, whichever comes first. Started with `codex --no-daemon`, the card
  disappears within a second of quitting
- With the npm package or the desktop app, turnray can fail to find Codex's process. Then
  a card for a killed session disappears only after 24 hours
- Codex in a herdr pane is shown once if herdr's Codex integration is installed
  (`herdr integration install codex`) and Codex is started with `codex --no-daemon`:
  turnray matches the plugin's report to herdr's agent by session, and only then does
  herdr learn the session. Otherwise the same Codex is shown twice, once by herdr and
  once by the plugin
