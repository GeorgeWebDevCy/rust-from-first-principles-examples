#!/usr/bin/env bash
# Packages a release build of lumen for one target:
#   scripts/package.sh TARGET
# It expects `cargo build --profile dist --target TARGET -p lumen-cli` to have
# run, and writes dist/lumen-VERSION-TARGET.zip (Windows) or .tar.gz (others),
# with its SHA-256 checksum beside it. It runs on Linux, macOS and Windows (in
# Git Bash, as GitHub's Windows runners provide).
set -euo pipefail

target="$1"
version=$(cargo metadata --format-version 1 --no-deps \
  | sed -n 's/.*"name":"lumen-cli","version":"\([^"]*\)".*/\1/p')
if [ -z "$version" ]; then
  echo "package.sh: cannot find lumen-cli's version" >&2
  exit 1
fi

name="lumen-$version-$target"
case "$target" in
  *windows*) binary="lumen.exe"; archive="$name.zip" ;;
  *) binary="lumen"; archive="$name.tar.gz" ;;
esac

rm -rf "dist/$name"
mkdir -p "dist/$name"
cp "target/$target/dist/$binary" README.md CHANGELOG.md LICENSE lumen.example.toml "dist/$name/"

cd dist
case "$archive" in
  *.zip) powershell -NoProfile -Command "Compress-Archive -Path '$name' -DestinationPath '$archive'" ;;
  *) tar -czf "$archive" "$name" ;;
esac
rm -rf "$name"

# sha256sum on Linux and Windows, shasum on macOS; both write "HASH  FILE".
if command -v sha256sum > /dev/null; then
  sha256sum "$archive" > "$archive.sha256"
else
  shasum -a 256 "$archive" > "$archive.sha256"
fi
cat "$archive.sha256"
