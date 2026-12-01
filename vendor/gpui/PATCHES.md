# GPUI compatibility patch

Upstream: crates.io `gpui` 0.2.2, package SHA-256 `979b45cfa6ec723b6f42330915a1b3769b930d02b2d505f9697f8ca602bee707`.
Original Apache-2.0 licensing and source notices are retained.

The Wayland clipboard previously advertised only text MIME types and sent only
text payloads even for `ClipboardEntry::Image`. `client.rs` now advertises the
actual image MIME types (and text only when present). `clipboard.rs` sends the
matching encoded image bytes through the asynchronous data-source writer, with
a nonblocking descriptor so large images cannot block the UI on a slow reader.
The selection uses the most recent keyboard or pointer serial (tracked in
`serial.rs`), including pointer-only captures and serial-number wraparound.
No clipboard subprocess or extra runtime dependency is introduced.

The changes are in `src/platform/linux/wayland/client.rs` and
`src/platform/linux/wayland/clipboard.rs`, plus input serial tracking in `serial.rs`. `scripts/region_smoke.py` exercises
real Wayland PNG offers and checks their decoded pixels against native exports.

Startup: Wayland Vulkan device initialization now runs concurrently with
display/keyboard setup. Cosmic Text discovers the complete host font database
on a worker, joining on first text use before adding bundled fonts. This
overlaps font discovery with Vulkan initialization without replacing the font
database or invalidating font IDs after shaping begins. No font families or
fallbacks are removed. Changes are in `wayland/client.rs` and `text_system.rs`.

Font index: `font_index.rs` saves the discovered face list (path, index,
names, style, weight, stretch, monospace flag) to
`$XDG_CACHE_HOME/<executable>/font-index-v1.json`, stamped with the
modification times of every font directory and fontconfig file. When none
changed, the database is rebuilt from the index without opening any font file
(faces load lazily on first use), so a cold start no longer reads the header of
every installed font. Any font or fontconfig change triggers one full rescan.
Family language tags are not kept; GPUI and Cosmic Text match on names only.
