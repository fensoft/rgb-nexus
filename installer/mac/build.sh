#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
export MACOSX_DEPLOYMENT_TARGET=12.0
name="RGB Nexus"
identifier=info.fensoft.rgbhub
manifest=Cargo.toml
if [[ $# == 1 && $1 == --studio ]]; then
    name="RGB Nexus Studio"
    identifier=info.fensoft.rgbhub.studio
    manifest=studio/Cargo.toml
elif [[ $# != 0 ]]; then
    echo "Usage: $0 [--studio]" >&2
    exit 2
fi
version=$(awk -F'"' '/^version *=/{print $2;exit}' "$manifest")
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
mkdir -p target dist
work=$(mktemp -d "$PWD/target/mac.XXXXXXXX")
app="$work/$name.app"
bin="$app/Contents/MacOS/$name"
res="$app/Contents/Resources"
mkdir -p "$(dirname "$bin")" "$res" "$work/Icon.iconset"
cp docs/OUTPUTS.md assets/fensoft.png "$res/"
cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>$name</string>
<key>CFBundleName</key><string>$name</string>
<key>CFBundleIdentifier</key><string>$identifier</string>
<key>CFBundleIconFile</key><string>Icon</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>$version</string>
<key>LSMinimumSystemVersion</key><string>$MACOSX_DEPLOYMENT_TARGET</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
EOF
if [[ $manifest == studio/* ]]; then
    plutil -insert NSMicrophoneUsageDescription -string \
        'Use the audio device you selected to animate lighting in time with sound.' "$app/Contents/Info.plist"
    mkdir -p "$res/assets"
    cp assets/AudioSpectrum.html "$res/assets/"
fi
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
if [[ $manifest != studio/* ]]; then
    cargo test --locked --release --lib
fi
for arch in arm64 x86_64; do
    target="$arch-apple-darwin"
    if [[ $arch == arm64 ]]; then target=aarch64-apple-darwin; fi
    if [[ $manifest == studio/* ]]; then
        if [[ $arch == "$(uname -m)" ]]; then
            cargo test --manifest-path "$manifest" --locked --release \
                --target "$target" --target-dir studio/target
        fi
        cargo build --manifest-path "$manifest" --locked --release --bin nexus-studio \
            --target "$target" --target-dir studio/target
        cp "studio/target/$target/release/nexus-studio" "$work/$arch"
        continue
    fi
    cargo rustc --locked --release --lib --target "$target" --crate-type staticlib
    xcrun swiftc -swift-version 5 -O -target "$arch-apple-macosx$MACOSX_DEPLOYMENT_TARGET" \
      -import-objc-header installer/mac/Hub.h installer/mac/main.swift \
      "target/$target/release/librgb_hub.a" -framework IOKit -framework CoreFoundation \
      -framework AppKit -o "$work/$arch"
done
lipo -create "$work/arm64" "$work/x86_64" -output "$bin"
lipo "$bin" -verify_arch arm64 x86_64
codesign --force --sign - "$app"
codesign --verify --strict "$app"
(cd / && "$bin" --self-test)
pkg="$PWD/dist/${name// /-}-$version-macos-universal.pkg"
pkgbuild --component "$app" --install-location /Applications --identifier "$identifier.pkg" --version "$version" "$pkg"
pkgutil --payload-files "$pkg" > "$work/payload.txt"
grep "Contents/MacOS/$name$" "$work/payload.txt"
if [[ $manifest == studio/* ]]; then
    grep 'Contents/Resources/assets/AudioSpectrum\.html$' "$work/payload.txt"
fi
(cd dist && shasum -a 256 "$(basename "$pkg")" > "$(basename "$pkg").sha256")
