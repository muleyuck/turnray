# Settings and log

## Settings

Press ⚙ at the bottom of the panel to switch it to its settings, where you can:

- Pick the style (**Simple** / **Full**)
- Reorder the priority with each status's ↑ and ↓. The default is
  blocked → done → idle → working → unknown. The menu bar and the list share this order,
  so the icon on show is always the head of the list
- Start turnray at login (**Launch at login**, macOS 13 or later). This one is not saved
  with the others: macOS keeps it, and it shows up in **System Settings > General > Login
  Items**
- Find the log (**Show Log in Finder**)

Settings are saved to `~/Library/Application Support/turnray/settings`.

<img src="images/settings.png" alt="The settings view" width="312">

## Log

turnray writes warnings and errors to `~/Library/Logs/turnray/turnray.log`, which
Console.app also lists under **Log Reports**. Before it passes 1 MB, it is moved to
`turnray.log.old`. **Show Log in Finder** in the settings opens a Finder window with it
selected.
