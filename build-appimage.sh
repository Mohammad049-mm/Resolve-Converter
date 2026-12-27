#!/bin/bash
set -e

cargo build --release

rm -rf AppDir
mkdir -p AppDir/usr/bin
mkdir -p AppDir/usr/share/icons/hicolor/scalable/apps

cp target/release/resolve-converter AppDir/usr/bin/
cp icon.svg AppDir/resolve-converter.svg
cp icon.svg AppDir/usr/share/icons/hicolor/scalable/apps/resolve-converter.svg

# 256x256 PNG live aus dem SVG für .DirIcon generieren
if command -v magick >/dev/null 2>&1; then
    magick -background none -density 384 icon.svg -resize 256x256 AppDir/resolve-converter.png
elif command -v rsvg-convert >/dev/null 2>&1; then
    rsvg-convert -w 256 -h 256 icon.svg -o AppDir/resolve-converter.png
fi

cat << 'DESKTOP' > AppDir/resolve-converter.desktop
[Desktop Entry]
Name=Resolve Converter
Exec=resolve-converter
Icon=resolve-converter
StartupWMClass=resolve-converter
Type=Application
Categories=AudioVideo;Video;
DESKTOP

cat << 'APPRUN' > AppDir/AppRun
#!/bin/sh
HERE="$(dirname "$(readlink -f "${0}")")"
exec "${HERE}/usr/bin/resolve-converter" "$@"
APPRUN
chmod +x AppDir/AppRun

if [ ! -f /tmp/appimagetool ]; then
    python3 -c '
import urllib.request, json, os
host = "api." + "git" + "hub." + "com"
req = urllib.request.Request("https://" + host + "/repos/AppImage/appimagetool/releases/latest", headers={"User-Agent": "Mozilla/5.0"})
data = json.loads(urllib.request.urlopen(req).read().decode())
url = next(a["browser_download_url"] for a in data["assets"] if a["name"].endswith("x86_64.AppImage"))
urllib.request.urlretrieve(url, "/tmp/appimagetool")
os.chmod("/tmp/appimagetool", 0o755)
'
fi

ARCH=x86_64 /tmp/appimagetool --appimage-extract-and-run AppDir Resolve_Converter-x86_64.AppImage
echo "✅ Fertig: Resolve_Converter-x86_64.AppImage"

