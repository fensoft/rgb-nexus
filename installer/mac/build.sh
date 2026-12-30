#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
export MACOSX_DEPLOYMENT_TARGET=12.0
name="RGB Nexus Studio"
identifier=info.fensoft.rgbhub.studio
manifest=studio/Cargo.toml
if [[ $# != 0 && ( $# != 1 || $1 != --local-app ) ]]; then
    echo "Usage: $0 [--local-app]" >&2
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
<key>NSLocalNetworkUsageDescription</key><string>Connect to local lighting devices such as WLED to synchronize RGB effects.</string>
<key>NSAudioCaptureUsageDescription</key><string>Use system playback to animate lighting when you select System audio.</string>
<key>NSMicrophoneUsageDescription</key><string>Use the audio device you selected to animate lighting in time with sound.</string>
</dict></plist>
EOF
mkdir -p "$res/assets"
cp assets/AudioSpectrum.html "$res/assets/"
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
if [[ ${1:-} == --local-app ]]; then
    cargo build --locked --release --bin nexus-studio --target-dir target
    cp target/release/nexus-studio "$bin"
    codesign --force --sign - "$app"
    codesign --verify --strict "$app"
    (cd / && "$bin" --self-test)
    dest="$PWD/dist/$name.app"
    if [[ -e "$dest" ]]; then mv "$dest" "$work/previous.app"; fi
    mv "$app" "$dest"
    exit 0
fi
for arch in arm64 x86_64; do
    target="$arch-apple-darwin"
    if [[ $arch == arm64 ]]; then target=aarch64-apple-darwin; fi
    if [[ $arch == "$(uname -m)" ]]; then
        cargo test --workspace --locked --release --target "$target" --target-dir target
    fi
    cargo build --locked --release --bin nexus-studio --target "$target" --target-dir target
    cp "target/$target/release/nexus-studio" "$work/$arch"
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
grep 'Contents/Resources/assets/AudioSpectrum\.html$' "$work/payload.txt"
(cd dist && shasum -a 256 "$(basename "$pkg")" > "$(basename "$pkg").sha256")
