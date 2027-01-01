# herdr

turnray runs `herdr agent list` every second. It looks for `herdr` in these directories,
in order:

1. `/opt/homebrew/bin`
2. `/usr/local/bin`
3. `/opt/local/bin`
4. `/usr/bin`
5. `~/.local/bin`
6. `~/.cargo/bin`

If none has it, turnray falls back to `command -v herdr` in a zsh login shell (`zsh -l`:
`.zprofile` is read, `.zshrc` is not).

If herdr's agents don't show up, check that `herdr` is in one of those places. herdr is
never an error: when it is missing, not running or failing, turnray shows nothing from it
and no warning triangle.
