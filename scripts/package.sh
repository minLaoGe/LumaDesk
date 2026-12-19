#!/bin/bash
# Build, sign and validate a local arm64 app bundle and a portable ZIP.
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."

if [[ "$(uname -s)" != Darwin || "$(uname -m)" != arm64 ]]; then
    echo "请在 Apple 芯片 Mac 的原生终端中打包。" >&2
    exit 1
fi

export MACOSX_DEPLOYMENT_TARGET=14.0
export CARGO_TARGET_DIR="$PWD/target/Build.noindex"
# Panic messages in dependencies can embed an absolute Cargo path.
# Preserve existing flags and handle spaces in the builder's home directory.
if [[ -n "${CARGO_ENCODED_RUSTFLAGS:-}" ]]; then
    CARGO_ENCODED_RUSTFLAGS+=$'\x1f'
elif [[ -n "${RUSTFLAGS:-}" ]]; then
    CARGO_ENCODED_RUSTFLAGS="${RUSTFLAGS// /$'\x1f'}"$'\x1f'
fi
export CARGO_ENCODED_RUSTFLAGS="${CARGO_ENCODED_RUSTFLAGS:-}--remap-path-prefix=$HOME=/build"
cargo build --locked --release

bundle_id=local.lumadesk.mac
app_name=LumaDesk.app
archive=LumaDesk-macOS-arm64.zip
out_app="dist/Build.noindex/$app_name"
out_archive="dist/$archive"
if [[ -L dist || -L dist/Build.noindex || -L "$out_app" || -L "$out_archive" || -L dist/SHA256SUMS.txt ]]; then
    echo "打包输出路径含符号链接，已停止以避免覆盖其他文件。" >&2
    exit 1
fi
mkdir -p dist/Build.noindex
# Sign and verify in a non-synced temporary folder. File providers can
# attach FinderInfo to .app folders while the compiler is still building.
stage="$(mktemp -d "${TMPDIR:-/tmp}/lumadesk-package.XXXXXX")"
trap 'rm -rf -- "$stage"' EXIT

app="$stage/$app_name"
contents="$app/Contents"
mkdir -p "$contents/MacOS" "$contents/Resources"
install -m 755 "$CARGO_TARGET_DIR/release/lumadesk" "$contents/MacOS/lumadesk"
xcrun lipo "$contents/MacOS/lumadesk" -verify_arch arm64
xcrun swift scripts/icon.swift "$stage/LumaDesk.iconset"
iconutil -c icns "$stage/LumaDesk.iconset" -o "$contents/Resources/LumaDesk.icns"

cat > "$contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key><string>zh-Hans</string>
    <key>CFBundleLocalizations</key><array><string>zh-Hans</string><string>en</string></array>
    <key>CFBundleDisplayName</key><string>LumaDesk</string>
    <key>CFBundleExecutable</key><string>lumadesk</string>
    <key>CFBundleIconFile</key><string>LumaDesk.icns</string>
    <key>CFBundleIdentifier</key><string>$bundle_id</string>
    <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
    <key>CFBundleName</key><string>LumaDesk</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>0.8.0</string>
    <key>CFBundleVersion</key><string>9</string>
    <key>LSMinimumSystemVersion</key><string>$MACOSX_DEPLOYMENT_TARGET</string>
    <key>LSMultipleInstancesProhibited</key><true/>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSPrincipalClass</key><string>NSApplication</string>
    <key>NSScreenCaptureUsageDescription</key>
    <string>仅在你主动开启屏幕预览后，读取所选显示器的画面并在本机显示。</string>
</dict>
</plist>
PLIST

mkdir -p "$contents/Resources/en.lproj" "$contents/Resources/zh-Hans.lproj"
cat > "$contents/Resources/en.lproj/InfoPlist.strings" <<'EN'
"NSScreenCaptureUsageDescription" = "LumaDesk previews the display or window you choose locally when you start Picture in Picture.";
EN
cat > "$contents/Resources/zh-Hans.lproj/InfoPlist.strings" <<'ZH'
"NSScreenCaptureUsageDescription" = "仅在你主动开启画中画后，在本机预览你选择的显示器或窗口。";
ZH
plutil -lint "$contents/Info.plist" "$contents"/Resources/*.lproj/InfoPlist.strings
codesign --force --sign - --timestamp=none "$app"
codesign --verify --deep --strict --verbose=2 "$app"

# Make LumaDesk.app the only top-level item and verify the extracted signature.
ditto -c -k --keepParent --norsrc "$app" "$stage/$archive"
unzip -Z1 "$stage/$archive" | awk '
    !/^LumaDesk[.]app\// || /(^|\/)\.\.(\/|$)/ { bad = 1 }
    END { exit (bad || !NR) }'
ditto -x -k "$stage/$archive" "$stage/unpacked"
test -x "$stage/unpacked/$app_name/Contents/MacOS/lumadesk"
codesign --verify --deep --strict "$stage/unpacked/$app_name"

# Do not remove unrelated items found under an expected output name.
if [[ -e "$out_archive" ]]; then
    if [[ ! -f "$out_archive" ]] ||
        ! old_id="$(unzip -p "$out_archive" "$app_name/Contents/Info.plist" | plutil -extract CFBundleIdentifier raw -)" ||
        [[ "$old_id" != "$bundle_id" ]]; then
        echo "$out_archive 已存在，无法确认为此项目的压缩包。" >&2
        exit 1
    fi
fi
if [[ -e "$out_app" ]]; then
    old_id="$(plutil -extract CFBundleIdentifier raw "$out_app/Contents/Info.plist" 2>/dev/null || true)"
    if [[ "$old_id" != "$bundle_id" ]]; then
        echo "$out_app 已存在，无法确认为此项目的应用包。" >&2
        exit 1
    fi
    mv "$out_app" "$stage/previous.app"
fi
mv "$app" "$out_app"
mv -f "$stage/$archive" "$out_archive"
(cd dist && shasum -a 256 "$archive") > "$stage/SHA256SUMS.txt"
mv -f "$stage/SHA256SUMS.txt" dist/SHA256SUMS.txt
printf '已生成 %s/%s 和 %s/%s\n' "$PWD" "$out_app" "$PWD" "$out_archive"
