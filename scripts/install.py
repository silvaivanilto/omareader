#!/usr/bin/env python3
"""Install or remove Omareader: the binary, its desktop entry, icons and licenses.

Every file is staged beside its destination and renamed into place, so a running
reader is never overwritten mid-file and an interrupted install leaves the old
copy working.
"""
import argparse
import os
import shutil
import subprocess
from pathlib import Path
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--prefix', default='/usr/local')
parser.add_argument('--destdir', default='')
parser.add_argument('--binary', default='target/release/omareader')
parser.add_argument('--uninstall', action='store_true')
args = parser.parse_args()
root = Path(__file__).resolve().parent.parent
prefix = Path(args.destdir) / args.prefix.lstrip('/') if args.destdir else Path(args.prefix)
executable = Path(args.prefix) / 'bin/omareader'

LICENSES = [
    ('LICENSE', 'LICENSE'),
    ('THIRD_PARTY.md', 'THIRD_PARTY.md'),
    ('assets/icons/LICENSE', 'LUCIDE-LICENSE'),
    ('assets/AGPL-3.0.txt', 'MUPDF-AGPL-3.0'),
    ('assets/fonts/OFL.txt', 'FONT-OFL'),
    ('assets/fonts/Droid-NOTICE', 'DROID-NOTICE'),
]
FILES = [
    'bin/omareader',
    'share/applications/omareader.desktop',
    'share/icons/hicolor/scalable/apps/omareader.svg',
    'share/icons/hicolor/512x512/apps/omareader.png',
] + ['share/licenses/omareader/' + name for _, name in LICENSES]


def is_omarchy_themed_icon_link(path: Path) -> bool:
    """Omarchy icon themes may replace an app icon with a symlink; keep it."""
    if not path.is_symlink():
        return False
    target = os.readlink(path)
    if not os.path.isabs(target):
        target = os.path.join(path.parent, target)
    themed_dir = os.path.realpath(Path.home() / '.local/state/omarchy/current/icons')
    return os.path.realpath(os.path.dirname(target)) == themed_dir


def install(relative, data, mode=0o644):
    destination = prefix / relative
    destination.parent.mkdir(parents=True, exist_ok=True)
    if is_omarchy_themed_icon_link(destination):
        return
    fd, staging = tempfile.mkstemp(prefix='.' + destination.name + '-', dir=destination.parent)
    try:
        with os.fdopen(fd, 'wb') as output:
            output.write(data)
            output.flush()
            os.fsync(output.fileno())
            os.fchmod(output.fileno(), mode)
        os.replace(staging, destination)
    finally:
        if os.path.exists(staging):
            os.unlink(staging)


if args.uninstall:
    template = Path.home() / '.config/omarchy/icons/papercraft/omareader.svg.tpl'
    if not args.destdir and template.exists():
        template.unlink()
        if shutil.which('omarchy-theme-set-icons'):
            subprocess.run(['omarchy-theme-set-icons'], check=False)
    for relative in FILES:
        path = prefix / relative
        if (path.exists() or path.is_symlink()) and not is_omarchy_themed_icon_link(path):
            path.unlink()
    licenses = prefix / 'share/licenses/omareader'
    if licenses.is_dir() and not any(licenses.iterdir()):
        licenses.rmdir()
    print(f'Removed Omareader from {prefix}')
    raise SystemExit

binary = root / args.binary
if not binary.is_file():
    raise SystemExit(f'{binary} is missing; run `cargo build --release --locked` first')
install('bin/omareader', binary.read_bytes(), 0o755)
desktop = (root / 'assets/omareader.desktop').read_text()
# Desktop entries do not search PATH reliably for every launcher, so name the
# installed binary. The path must stay unquoted for xdg-mime.
desktop = desktop.replace('Exec=omareader %f', f'Exec={executable} %f')
desktop = desktop.replace('TryExec=omareader', f'TryExec={executable}')
install('share/applications/omareader.desktop', desktop.encode())
# On Omarchy, add the icon to the user's Papercraft set so it is redrawn in the
# theme's colors on every theme switch, as Folio's and Hype's are. Omarchy links
# its drawing into hicolor only where no icon is installed yet, so this comes
# first, and the plain icon below then leaves that link alone.
if not args.destdir and shutil.which('omarchy-theme-set-icons'):
    template = Path.home() / '.config/omarchy/icons/papercraft/omareader.svg.tpl'
    template.parent.mkdir(parents=True, exist_ok=True)
    template.write_bytes((root / 'assets/icons/omareader.svg.tpl').read_bytes())
    subprocess.run(['omarchy-theme-set-icons'], check=False)
install('share/icons/hicolor/scalable/apps/omareader.svg', (root / 'assets/icons/omareader.svg').read_bytes())
install('share/icons/hicolor/512x512/apps/omareader.png', (root / 'assets/icons/omareader.png').read_bytes())
for source, name in LICENSES:
    install('share/licenses/omareader/' + name, (root / source).read_bytes())

print(f'Installed Omareader under {prefix}')
