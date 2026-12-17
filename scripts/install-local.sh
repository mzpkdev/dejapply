#!/usr/bin/env bash
# Builds the desktop app and the MCP server and installs both for the current user, no sudo:
#   ~/.local/bin/hopesndreams            desktop app, with a menu entry
#   ~/.cargo/bin/hopesndreams-mcp        MCP server that Claude Code starts
# Rerun after any change. Both are installed together so they always agree on the database
# schema. Your data in ~/.local/share/hopesndreams is never touched.
set -euo pipefail
cd "$(dirname "$0")/.."

pnpm tauri build --no-bundle
cargo install --locked --path crates/mcp

bin="$HOME/.local/bin/hopesndreams"
apps="$HOME/.local/share/applications"
install -Dm755 target/release/hopesndreams "$bin"
install -Dm644 src-tauri/icons/128x128.png "$HOME/.local/share/icons/hicolor/128x128/apps/hopesndreams.png"
install -Dm644 src-tauri/icons/icon.png "$HOME/.local/share/icons/hicolor/512x512/apps/hopesndreams.png"
mkdir -p "$apps"
cat > "$apps/hopesndreams.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=hopesndreams
Comment=Job applications you have sent
Exec=$bin
Icon=hopesndreams
Terminal=false
Categories=Office;
StartupWMClass=hopesndreams
EOF
update-desktop-database "$apps" 2>/dev/null || true

echo
echo "Installed $bin and $(command -v hopesndreams-mcp || echo "$HOME/.cargo/bin/hopesndreams-mcp")."
if pgrep -x hopesndreams >/dev/null; then
  echo "hopesndreams is running: close it and reopen to get the new version."
fi
echo "Claude sessions already running keep the old MCP server until they restart."
