# Claude Code plugin

See the [README](../README.md#claude-code-plugin) for how to install it.

## Update and remove

- Third-party marketplaces don't auto-update by default. Update with
  `claude plugin update turnray@turnray`, or turn auto-update on for the marketplace
- Remove it with `claude plugin uninstall turnray@turnray`. Deleting the app leaves the
  plugin installed, but it does nothing without the app

## How exact the status is

The plugin's hooks report each Claude Code session's events to turnray, which turns them
into a status. This is an approximation:

- **done** and **idle** are not told apart: a session stays done until its next prompt,
  whether or not you have seen it
- After you deny a permission the session stays **blocked**, and after you interrupt with
  <kbd>Esc</kbd> it stays **working**, until the next prompt or exit. Claude Code sends no
  event for either
- A killed session disappears within a second
- Claude Code in a herdr pane is shown through herdr only, which reads the screen and is
  more accurate. Use it for the exact status
