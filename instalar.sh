#!/usr/bin/env bash
# Instala Despeje para tu usuario. Sólo pide contraseña si faltan paquetes.
set -euo pipefail
l="${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}"
di() { case "$l" in es*) echo "$1";; *) echo "$2";; esac; }
cd "$(dirname "$(readlink -f "$0")")"
[ "$(id -u)" -ne 0 ] || { di "Córrelo sin sudo." "Run it without sudo."; exit 1; }
command -v pacman >/dev/null || { di "Despeje sólo funciona en Arch, CachyOS y derivadas." "Despeje only works on Arch, CachyOS and derivatives."; exit 1; }

faltan=()
command -v cargo >/dev/null || faltan+=(rust)
for p in gtk4 libadwaita polkit pkgconf gcc; do pacman -T "$p" >/dev/null || faltan+=("$p"); done
if [ ${#faltan[@]} -gt 0 ]; then di "Faltan: ${faltan[*]}" "Missing: ${faltan[*]}"; sudo pacman -S --needed "${faltan[@]}"; fi

cargo build --release --locked
bin="$HOME/.local/bin"; apps="$HOME/.local/share/applications"; iconos="$HOME/.local/share/icons/hicolor/scalable/apps"
mkdir -p "$bin" "$apps" "$iconos"
rm -f "$bin/despeje"
install -m755 target/release/despeje "$bin/despeje"
install -m644 data/dev.codebynas.Despeje.svg "$iconos/"
sed "s#@BIN@#$bin/despeje#" data/dev.codebynas.Despeje.desktop > "$apps/dev.codebynas.Despeje.desktop"
di "Listo. Busca Despeje en tu lanzador, o corre: $bin/despeje" "Done. Look for Despeje in your launcher, or run: $bin/despeje"
