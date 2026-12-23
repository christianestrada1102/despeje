#!/usr/bin/env bash
# Instala Despeje para tu usuario. Sólo pide contraseña si faltan paquetes.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"
[ "$(id -u)" -ne 0 ] || { echo "Córrelo sin sudo."; exit 1; }
command -v pacman >/dev/null || { echo "Despeje sólo funciona en Arch, CachyOS y derivadas."; exit 1; }

faltan=()
command -v cargo >/dev/null || faltan+=(rust)
for p in gtk4 libadwaita polkit pkgconf gcc; do pacman -T "$p" >/dev/null || faltan+=("$p"); done
if [ ${#faltan[@]} -gt 0 ]; then echo "Faltan: ${faltan[*]}"; sudo pacman -S --needed "${faltan[@]}"; fi

cargo build --release --locked
bin="$HOME/.local/bin"; apps="$HOME/.local/share/applications"; iconos="$HOME/.local/share/icons/hicolor/scalable/apps"
mkdir -p "$bin" "$apps" "$iconos"
rm -f "$bin/despeje"
install -m755 target/release/despeje "$bin/despeje"
install -m644 data/dev.codebynas.Despeje.svg "$iconos/"
sed "s#@BIN@#$bin/despeje#" data/dev.codebynas.Despeje.desktop > "$apps/dev.codebynas.Despeje.desktop"
echo "Listo. Busca Despeje en tu lanzador, o corre: $bin/despeje"
