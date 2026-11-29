# Instructions for agents

## Keep the installed copy current

The user wants their installed Omareader updated after application changes.
Updating only the repository or `target/release` does not finish a task.

After changing code, runtime assets, dependencies or packaging:

1. Run the checks:
   ```sh
   cargo fmt --all --check
   cargo clippy --locked --all-targets -- -D warnings
   cargo test --locked
   ```
   For interaction changes, run the relevant Wayland scripts in `scripts/` with an
   isolated `--library` and `--config`, and give focus back afterwards.
2. Install:
   ```sh
   make install PREFIX="$HOME/.local"
   ```
   This builds the release binary and installs `~/.local/bin/omareader`, the desktop
   entry, the icons and the licenses. Every file is staged and renamed into place,
   so a running reader keeps working; it picks up the new build when reopened.
   On Omarchy it also places `omareader.svg.tpl` in
   `~/.config/omarchy/icons/papercraft/` and redraws the icons.
3. Verify:
   ```sh
   cmp target/release/omareader ~/.local/bin/omareader
   ~/.local/bin/omareader --version
   ```
4. Report what changed, how it was verified, and that the installed copy was
   updated, or what blocked it.

Documentation-only changes need no reinstall. Don't kill or restart the user's
running reader without asking.

## Desktop integration

The desktop entry is `~/.local/share/applications/omareader.desktop`, with
`Exec=` and `TryExec=` holding the absolute, unquoted path of the installed binary
(this machine's `xdg-mime` skips quoted executables). The user chose it as the
default for PDF and EPUB; keep the entry id and leave other MIME associations alone.
After changing it:

```sh
desktop-file-validate ~/.local/share/applications/omareader.desktop
update-desktop-database ~/.local/share/applications
xdg-mime query default application/pdf
```

## Boundaries

Use the Omarchy skill for desktop configuration, back up configuration before
editing it, and never modify `/usr/share/omarchy/`. Keep PDF and EPUB processing in
the bundled MuPDF engine: no Poppler, Calibre or other runtime tools. Keep the
license notices in `THIRD_PARTY.md` in step with what is bundled.
