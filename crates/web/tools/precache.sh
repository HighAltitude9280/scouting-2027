#!/bin/sh
# Trunk post_build hook: writes precache-manifest.js listing every built file.
set -eu
cd "$TRUNK_STAGING_DIR"
files=$(find . -type f ! -name 'sw.js' ! -name 'precache-manifest.js' | sed 's|^\./||' | sort)
version=$(cat $files | sha256sum | cut -c1-16)
{
  printf 'self.CACHE_VERSION = "%s";\nself.PRECACHE = ["./"' "$version"
  for f in $files; do printf ', "%s"' "$f"; done
  printf '];\n'
} > precache-manifest.js
