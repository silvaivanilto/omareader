# Third-party components

Omareader's source is licensed GPL-3.0-or-later.

- **MuPDF** 0.8.0 (mupdf-rs and the bundled MuPDF C engine) is statically linked and
  licensed AGPL-3.0, so the combined program is distributed under its terms. The
  text is in `assets/AGPL-3.0.txt`; source and dependency notices are at
  https://github.com/messense/mupdf-rs/tree/v0.8.0 . Its URW base14 and Droid
  fallback fonts keep their notices (`assets/fonts/Droid-NOTICE`).
- **GPUI** 0.2.2 is Apache-2.0. It is vendored in `vendor/gpui` with patches for the
  Wayland image clipboard and startup, which keep its license.
- **JetBrainsMono Nerd Font** (`assets/fonts/ReaderMono.ttf`) is under the SIL Open
  Font License (`assets/fonts/OFL.txt`).
- **Lucide** icons keep their ISC/Feather notices (`assets/icons/LICENSE`).
- `vendor/xattr` keeps its MIT/Apache-2.0 notices. Other Rust crates keep the
  licenses listed in `Cargo.lock` and their sources.

Some preference names, key notation and command help descend from
[Sioyek](https://github.com/ahrm/sioyek) (GPL-3.0-or-later), by way of
[Omapdf](https://github.com/qwlp/omapdf).
