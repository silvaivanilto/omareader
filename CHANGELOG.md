# Changelog

## 0.1.0

Omareader's first release, continuing Omapdf 0.0.4 under a new name.

- Print through the desktop's print dialog (`Ctrl+P`), with highlights embedded in
  a temporary copy and EPUBs laid out as PDF; the original is never modified.
- Presentation mode (`F5`): one page at a time on black, keyboard, click and wheel
  navigation, typed page jumps, a blank screen and a self-hiding pointer.
- A Papercraft icon drawn in the Omarchy theme's colors, redrawn on every theme switch.
- A new settings screen grouped in five sections with keyboard navigation; rarely
  used tuning moved under Advanced.
- Follows the theme and language from events instead of polling, and pauses its
  remaining checks while the window is inactive.
- Native install (`make install`, `install.sh`) instead of the portable bundle and
  AppImage; preferences and library are copied from Omapdf on first launch.
- A toolbar that gives way from the right as the window narrows, least used
  buttons first, so nothing is ever cut off; the help button left it (`?` and
  `F1` still show every shortcut).
- The command palette moved to `Ctrl+Shift+P`; `q` quits.
- Removed the legacy SQLite import, import reports and a set of obsolete command aliases.
