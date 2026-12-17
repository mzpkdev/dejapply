#!/usr/bin/env bash
# Builds the desktop app and the MCP server and installs both for the current user, no sudo:
#   ~/.local/bin/dejapply            desktop app, with a menu entry
#   ~/.cargo/bin/dejapply-mcp        MCP server that Claude Code starts
# Rerun after any change. Both are installed together so they always agree on the database
# schema. Your data in ~/.local/share/dejapply is never touched.
set -euo pipefail
cd "$(dirname "$0")/.."

legacy=$(<crates/core/legacy-app-name.txt)
if pgrep -x "$legacy" >/dev/null; then
  echo "Close $legacy before installing Déjà Apply." >&2
  exit 1
fi

pnpm tauri build --no-bundle
cargo install --locked --path crates/mcp

bin="$HOME/.local/bin/dejapply"
apps="$HOME/.local/share/applications"
install -Dm755 target/release/dejapply "$bin"
install -Dm644 src-tauri/icons/128x128.png "$HOME/.local/share/icons/hicolor/128x128/apps/dejapply.png"
install -Dm644 src-tauri/icons/icon.png "$HOME/.local/share/icons/hicolor/512x512/apps/dejapply.png"
mkdir -p "$apps"
cat > "$apps/dejapply.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Déjà Apply
Comment=Job applications you have sent
Exec=$bin
Icon=dejapply
Terminal=false
Categories=Office;
StartupWMClass=dejapply
EOF
# Retire only the files installed by the previous version.
rm -f "$HOME/.local/bin/$legacy" "$apps/$legacy.desktop" \
  "$HOME/.local/share/icons/hicolor/"{128x128,512x512}"/apps/$legacy.png"
if [[ -f "${CARGO_HOME:-$HOME/.cargo}/bin/$legacy-mcp" ]]; then
  cargo uninstall "$legacy-mcp"
fi
update-desktop-database "$apps" 2>/dev/null || true

echo
echo "Installed $bin and $(command -v dejapply-mcp || echo "$HOME/.cargo/bin/dejapply-mcp")."
if pgrep -x dejapply >/dev/null; then
  echo "Déjà Apply is running: close it and reopen to get the new version."
fi
echo "Claude sessions already running keep the old MCP server until they restart."
