PREFIX ?= /usr/local
DESTDIR ?=

.PHONY: build check test install uninstall
build:
	cargo build --release --locked

check:
	cargo fmt --all --check
	cargo clippy --locked --all-targets -- -D warnings

test:
	cargo test --locked

install: build
	python3 scripts/install.py --prefix "$(PREFIX)" --destdir "$(DESTDIR)"
	-update-desktop-database "$(DESTDIR)$(PREFIX)/share/applications" 2>/dev/null

uninstall:
	python3 scripts/install.py --uninstall --prefix "$(PREFIX)" --destdir "$(DESTDIR)"
	-update-desktop-database "$(DESTDIR)$(PREFIX)/share/applications" 2>/dev/null
