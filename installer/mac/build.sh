#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
export MACOSX_DEPLOYMENT_TARGET=12.0
version=$(awk -F'"' '/^version *=/{print $2;exit}' Cargo.toml)
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
mkdir -p target dist
work=$(mktemp -d "$PWD/target/mac.XXXXXXXX")
app="$work/RGB Nexus.app"
bin="$app/Contents/MacOS/RGB Nexus"
res="$app/Contents/Resources"
mkdir -p "$(dirname "$bin")" "$res" "$work/Icon.iconset"
cp docs/OUTPUTS.md assets/fensoft.png "$res/"
cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>RGB Nexus</string>
<key>CFBundleName</key><string>RGB Nexus</string>
<key>CFBundleIdentifier</key><string>info.fensoft.rgbhub</string>
<key>CFBundleIconFile</key><string>Icon</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>$version</string>
<key>LSMinimumSystemVersion</key><string>$MACOSX_DEPLOYMENT_TARGET</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
EOF
plutil -lint "$app/Contents/Info.plist"
for size in 16 32 128 256 512; do
    for scale in 1 2; do
        px=$((size*scale))
        suffix=""
        if [[ $scale == 2 ]]; then suffix="@2x"; fi
        sips -s format png -z "$px" "$px" assets/windows/studio.ico --out "$work/Icon.iconset/icon_${size}x${size}${suffix}.png" >/dev/null
    done
done
iconutil -c icns "$work/Icon.iconset" -o "$res/Icon.icns"
cargo test --locked --release --lib
for arch in arm64 x86_64; do
    target="$arch-apple-darwin"
    if [[ $arch == arm64 ]]; then target=aarch64-apple-darwin; fi
    cargo rustc --locked --release --lib --target "$target" --crate-type staticlib
    xcrun swiftc -swift-version 5 -O -target "$arch-apple-macosx$MACOSX_DEPLOYMENT_TARGET" \
      -import-objc-header installer/mac/Hub.h installer/mac/main.swift \
      "target/$target/release/librgb_hub.a" -framework IOKit -framework CoreFoundation \
      -framework AppKit -o "$work/$arch"
done
lipo -create "$work/arm64" "$work/x86_64" -output "$bin"
lipo -verify_arch arm64 x86_64 "$bin"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
"$bin" --self-test
pkg="$PWD/dist/RGB-Nexus-$version-macos-universal.pkg"
pkgbuild --component "$app" --install-location /Applications --identifier info.fensoft.rgbhub.pkg --version "$version" "$pkg"
pkgutil --payload-files "$pkg" | grep 'Contents/MacOS/RGB Nexus$'
(cd dist && shasum -a 256 "$(basename "$pkg")" > "$(basename "$pkg").sha256")