#!/bin/bash
# Produce a self-contained, locally signed app next to Cargo.toml.
set -euo pipefail
cd "$(dirname "$0")"
if ! command -v cargo >/dev/null && [[ -f "$HOME/.cargo/env" ]]; then
    source "$HOME/.cargo/env"
fi
export CARGO_TARGET_DIR="$PWD/target"
./build-release.sh
work="$(mktemp -d "$CARGO_TARGET_DIR/mac-package.XXXXXXXX")"
bundle="$work/Dornwacht.app"
icons="$work/Dornwacht.iconset"
mkdir -p "$icons" "$bundle/Contents/"{MacOS,Resources}
# Small sizes use a simplified silhouette. Render the larger representations
# from the vector master so Finder and the Dock can select the right scale.
sips -s format png assets/Dornwacht.svg --out "$work/icon.png" >/dev/null
for size in 16 32 128 256 512; do
    for scale in 1 2; do
        px=$((size*scale))
        suffix=""
        if [[ "$scale" == 2 ]]; then suffix="@2x"; fi
        out="$icons/icon_${size}x${size}${suffix}.png"
        if [[ "$px" -le 64 ]]; then
            cp "assets/icons/$px.png" "$out"
        else
            sips -z "$px" "$px" "$work/icon.png" --out "$out" >/dev/null
        fi
    done
done
iconutil -c icns "$icons" -o "$bundle/Contents/Resources/Abendtor.icns"
notices="$bundle/Contents/Resources/Licenses"
mkdir -p "$notices"
cp LICENSE assets/jersey10-OFL.txt THIRD-PARTY.txt SOURCES.md "$notices/"
rust_docs="$(rustc --print sysroot)/share/doc/rust"
cp "$rust_docs/COPYRIGHT-library.html" "$notices/"
cp -R "$rust_docs/licenses" "$notices/"
cp target/release/dornwacht "$bundle/Contents/MacOS/Dornwacht"
cat > "$bundle/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Dornwacht</string>
  <key>CFBundleIdentifier</key><string>local.dornwacht.game</string>
  <key>CFBundleVersion</key><string>4</string>
  <key>CFBundleShortVersionString</key><string>1.1.0</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleExecutable</key><string>Dornwacht</string>
  <key>CFBundleIconFile</key><string>Abendtor.icns</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
plutil -lint "$bundle/Contents/Info.plist"
icon_file="$(plutil -extract CFBundleIconFile raw -o - "$bundle/Contents/Info.plist")"
test -s "$bundle/Contents/Resources/$icon_file"
codesign --force --sign - "$bundle"
codesign --verify --strict "$bundle"
if [[ -e Dornwacht.app ]]; then
    mv Dornwacht.app "$work/previous.app"
fi
mv "$bundle" Dornwacht.app
echo "Fertig: $PWD/Dornwacht.app"
