# kitty

turnray reads the agent status that Claude Code and Codex report to kitty (kitty 0.50.0 or
later). It needs no plugin. Turn on remote control and shell integration in `kitty.conf`,
then restart kitty:

```conf
allow_remote_control socket-only
listen_on unix:kitty-{kitty_pid}
shell_integration enabled
```

Remote control lets any program of the same user drive kitty completely through its
socket. Turn it on only if you accept that.

Every second, turnray runs `kitten @ ls` once for each `kitty*` socket directly in your
temporary directory (`$TMPDIR`, else `getconf DARWIN_USER_TEMP_DIR`). It looks for `kitten`
in these places, in order, and does not fall back to a login shell:

1. `/Applications/kitty.app/Contents/MacOS/kitten`
2. `~/Applications/kitty.app/Contents/MacOS/kitten`
3. `/opt/homebrew/bin/kitten`
4. `/usr/local/bin/kitten`

- Only Claude Code and Codex are shown, the agents that send kitty an OSC 7501 record
- A card's title is the record's title when it has one, else the kitty window's title
- A record with `error` is shown as **done**
- **done** goes away when you focus the kitty window
- If you also installed the [Claude Code](claude-code.md) or [Codex](codex.md)
  plugin, a session that both report is shown once, with kitty's card, matched by the
  agent's process id
- kitty is never an error: with no `kitten`, no socket or no answer, turnray shows
  nothing from kitty
