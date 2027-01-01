# Rex

turnray reads the agent status that Claude Code and Codex report to Rex's terminal
blocks. It needs no plugin and no setting in Rex.

Every second, turnray runs one Lua script through `rex --autostart=false do`, which asks
every terminal block of every session for its records over a single connection. It never
starts a Rex server: while none is running, turnray shows nothing from Rex. It looks for
`rex` in these places, in order, and does not fall back to a login shell:

1. `~/Library/Application Support/com.superlogical.rex/RexServer/Versions/Current/Rex Server.app/Contents/MacOS/rex`
2. `/Applications/Rex Beta.app/Contents/Helpers/Rex Server.rex/Contents/MacOS/rex`

- Only Claude Code and Codex records are shown, one card per agent in a terminal block:
  the records Rex adds for each command the agent runs do not make cards of their own
- A card shows the state of the agent's own record, not of the commands it runs, and its
  title is that record's title when it has one, else the block's title
- A record with `error` is shown as **done**
- A **done** agent you have already looked at in Rex is shown as **idle**, as herdr shows it:
  turnray reads which statuses the Rex app has shown you from its preferences
  (`com.superlogical.rex`, `Workspace.programActivitySeen`). Rex does not document that key,
  so a Rex update can change it; then every finished agent stays **done**, as before
- To read a session, the script attaches to it, so `rex client ls` can list turnray's
  `rex` for the moment each poll takes
- If you also installed the [Claude Code](claude-code.md) or [Codex](codex.md)
  plugin, a session that both report is shown once, with Rex's card, matched by the
  agent's process id
- Rex is never an error: with no `rex`, no running server or no answer, turnray shows
  nothing from Rex
