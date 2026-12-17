#!/bin/sh
# Totipu on a connected iPhone: builds for aarch64-apple-ios, makes and signs its .app, installs
# and launches it with its console (the host's frame stats and panics).
#   ios/run-device.sh [--debug] [--no-launch]
# Adapted from DrawnUi.Rust's dev/ios/run-device.sh + bundle.sh + apps.sh for this single-package
# repo: everything the app shows (fonts, shaders, puzzles, art) is compiled in, so the .app carries
# no assets folder, and the icon is built from the Android adaptive icon.
# From the environment, else found:
#   IOS_DEVICE    devicectl id or UDID; default: the connected iPhone (more than one: set it)
#   IOS_IDENTITY  codesigning identity; default: the first "Apple Development" one
#   IOS_PROFILE   provisioning profile; default: the newest development profile that allows
#                 the bundle id (exactly or by its team's wildcard) and this device
# Skia comes prebuilt from the DrawnUi/rust-skia release by itself: set no FORCE_SKIA_* here, or
# skia-bindings keys the download by a hash it does not have and compiles Skia from source.
set -eu
cd "$(dirname "$0")/.."
root="$PWD"

profile=release
launch=yes
while [ $# -gt 0 ]; do
    case "$1" in
        --debug) profile=debug ;;
        --release) profile=release ;;
        --no-launch) launch=no ;;
        *) echo "unknown option $1"; exit 1 ;;
    esac
    shift
done

crate=totipu
name=Totipu
bundle=Totipu
bundle_id=net.drawnui.totipu
# The launch screen, before the app draws: the app's own night sky, so there is no white flash.
launch_color=071332
target=aarch64-apple-ios
platform=iPhoneOS

if [ "$profile" = release ]; then
    cargo build --target "$target" --release
else
    cargo build --target "$target"
fi

target_dir=$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')
out="$target_dir/$target/$profile"
app="$out/$bundle.app"
rm -rf "$app"
mkdir -p "$app"
cp "$out/$crate" "$app/$crate"

# The icon: the Android adaptive icon (aurora gradient + totipu foreground) flattened.
swift "$root/ios/make-icon.swift" "$root/android/res/drawable-nodpi/totipu.png" "$app/AppIcon60x60@2x.png" 120
swift "$root/ios/make-icon.swift" "$root/android/res/drawable-nodpi/totipu.png" "$app/AppIcon60x60@3x.png" 180

# UILaunchScreen takes its color from a named color, which only an asset catalog holds.
assets="$out/$bundle-assets.xcassets"
rm -rf "$assets"
mkdir -p "$assets/LaunchBackground.colorset"
printf '{"info":{"version":1,"author":"xcode"}}' > "$assets/Contents.json"
cat > "$assets/LaunchBackground.colorset/Contents.json" <<JSON
{"info":{"version":1,"author":"xcode"},"colors":[{"idiom":"universal","color":{"color-space":"srgb","components":{"red":"0x$(echo "$launch_color" | cut -c1-2)","green":"0x$(echo "$launch_color" | cut -c3-4)","blue":"0x$(echo "$launch_color" | cut -c5-6)","alpha":"1"}}}]}
JSON
xcrun actool --compile "$app" --platform iphoneos --minimum-deployment-target 14.0 \
    --target-device iphone --target-device ipad --output-format human-readable-text \
    --output-partial-info-plist "$out/$bundle-assets.plist" "$assets" >/dev/null
rm -rf "$assets" "$out/$bundle-assets.plist"

version=$(python3 - "$root/Cargo.toml" <<'PY'
import re, sys
print(re.search(r'^version\s*=\s*"([^"]+)"', open(sys.argv[1]).read(), re.M).group(1))
PY
)

cat > "$app/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleExecutable</key><string>$crate</string>
    <key>CFBundleIdentifier</key><string>$bundle_id</string>
    <key>CFBundleName</key><string>$bundle</string>
    <key>CFBundleDisplayName</key><string>$name</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleVersion</key><string>$version</string>
    <key>CFBundleShortVersionString</key><string>$version</string>
    <key>CFBundleSupportedPlatforms</key><array><string>$platform</string></array>
    <key>LSRequiresIPhoneOS</key><true/>
    <key>MinimumOSVersion</key><string>14.0</string>
    <key>UIDeviceFamily</key><array><integer>1</integer><integer>2</integer></array>
    <key>UILaunchScreen</key><dict><key>UIColorName</key><string>LaunchBackground</string></dict>
    <key>UIRequiresFullScreen</key><true/>
    <!-- The scene lifecycle, which apps linked with the iOS 27 SDK must adopt: drawnui's scene
         delegate puts the app's window in the scene. Naming it with a drawnui older than 1.2
         gives a black screen: the class would not exist. -->
    <key>UIApplicationSceneManifest</key>
    <dict>
        <key>UIApplicationSupportsMultipleScenes</key><false/>
        <key>UISceneConfigurations</key>
        <dict>
            <key>UIWindowSceneSessionRoleApplication</key>
            <array>
                <dict>
                    <key>UISceneConfigurationName</key><string>Default Configuration</string>
                    <key>UISceneDelegateClassName</key><string>DrawnUiSceneDelegate</string>
                </dict>
            </array>
        </dict>
    </dict>
    <!-- ProMotion: up to 120 Hz for the display link (drawnui::set_max_fps caps it). -->
    <key>CADisableMinimumFrameDurationOnPhone</key><true/>
    <key>UISupportedInterfaceOrientations</key>
    <array>
        <string>UIInterfaceOrientationPortrait</string>
        <string>UIInterfaceOrientationLandscapeLeft</string>
        <string>UIInterfaceOrientationLandscapeRight</string>
    </array>
    <key>CFBundleIcons</key>
    <dict>
        <key>CFBundlePrimaryIcon</key>
        <dict>
            <key>CFBundleIconFiles</key><array><string>AppIcon60x60</string></array>
        </dict>
    </dict>
</dict>
</plist>
PLIST

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The device: devicectl's identifier and its hardware UDID (profiles list UDIDs).
devices="$work/devices.json"
xcrun devicectl list devices --json-output "$devices" >/dev/null
found=$(python3 - "$devices" "${IOS_DEVICE:-}" <<'PY'
import json, sys
wanted, found = sys.argv[2], []
for d in json.load(open(sys.argv[1]))["result"]["devices"]:
    hw, props = d.get("hardwareProperties", {}), d.get("connectionProperties", {})
    if hw.get("deviceType") != "iPhone":
        continue
    ids = (d.get("identifier"), hw.get("udid"))
    if wanted and wanted not in ids:
        continue
    if not wanted and props.get("tunnelState") in ("disconnected", "unavailable"):
        continue
    found.append((d["identifier"], hw.get("udid"), d.get("deviceProperties", {}).get("name", "?")))
if len(found) > 1:
    print("more than one iPhone connected; set IOS_DEVICE to one of:", file=sys.stderr)
    for identifier, _, name in found:
        print(f"  {identifier}  {name}", file=sys.stderr)
    sys.exit(1)
if found:
    print(*found[0])
PY
) || exit 1
set -- $found
[ $# -ge 2 ] || { echo "no connected iPhone (IOS_DEVICE=${IOS_DEVICE:-})"; exit 1; }
device=$1 udid=$2 device_name=$3

identity="${IOS_IDENTITY:-$(security find-identity -v -p codesigning | grep -m1 'Apple Development' | sed -E 's/.*"(.*)"/\1/')}"
[ -n "$identity" ] || { echo "no Apple Development identity"; exit 1; }

# The profile: development (get-task-allow), the app's id or its team's wildcard, this device
# listed, not expired; the newest such one.
if [ -z "${IOS_PROFILE:-}" ]; then
    IOS_PROFILE=$(python3 - "$udid" "$bundle_id" <<'PY'
import glob, os, plistlib, subprocess, sys, datetime
udid, bundle_id, best = sys.argv[1], sys.argv[2], None
folders = ["~/Library/Developer/Xcode/UserData/Provisioning Profiles", "~/Library/MobileDevice/Provisioning Profiles"]
for path in (p for f in folders for p in glob.glob(os.path.join(os.path.expanduser(f), "*.mobileprovision"))):
    raw = subprocess.run(["security", "cms", "-D", "-i", path], capture_output=True).stdout
    try:
        p = plistlib.loads(raw)
    except Exception:
        continue
    e = p.get("Entitlements", {})
    app_id = e.get("application-identifier", "")
    team = (p.get("TeamIdentifier") or [""])[0]
    if not e.get("get-task-allow") or udid not in p.get("ProvisionedDevices", []):
        continue
    if app_id not in (f"{team}.{bundle_id}", f"{team}.*"):
        continue
    if p["ExpirationDate"] < datetime.datetime.now():
        continue
    if best is None or p["CreationDate"] > best[0]:
        best = (p["CreationDate"], path)
print(best[1] if best else "")
PY
)
fi
[ -n "$IOS_PROFILE" ] || { echo "no development profile for $bundle_id with this iPhone ($udid)"; exit 1; }

# Entitlements from the profile, the app id narrowed from a wildcard to ours.
security cms -D -i "$IOS_PROFILE" > "$work/profile.plist"
python3 - "$work/profile.plist" "$work/entitlements.plist" "$bundle_id" <<'PY'
import plistlib, sys
p = plistlib.load(open(sys.argv[1], "rb"))
e = p["Entitlements"]
team = p["TeamIdentifier"][0]
out = {
    "application-identifier": f"{team}.{sys.argv[3]}",
    "com.apple.developer.team-identifier": team,
    "get-task-allow": e.get("get-task-allow", True),
}
plistlib.dump(out, open(sys.argv[2], "wb"))
PY
cp "$IOS_PROFILE" "$app/embedded.mobileprovision"
codesign --force --sign "$identity" --entitlements "$work/entitlements.plist" --timestamp=none "$app"

echo "installing on $device_name ($device), signed by $identity"
xcrun devicectl device install app --device "$device" "$app"
[ "$launch" = yes ] || { echo "installed: $app"; exit 0; }
echo "launching (Ctrl+C stops the console; the app keeps running)"
xcrun devicectl device process launch --device "$device" --terminate-existing --console "$bundle_id"
