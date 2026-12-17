#!/usr/bin/env bash
set -euo pipefail

# validate-version.sh <tag-ref>
#   Validates tag version matches Cargo.toml.

if [ $# -ne 1 ]; then
  echo "usage: validate-version.sh <tag-ref>" >&2
  exit 1
fi

TAG_REF="$1"
TAG_VERSION="${TAG_REF#*/}"
[ -z "$TAG_VERSION" ] && { echo "cannot extract version from tag: $TAG_REF" >&2; exit 1; }
EXPECTED="${TAG_VERSION#v}"

CARGO_VERSION=$(grep '^version = ' Cargo.toml | head -1 | sed 's/version = "\(.*\)"/\1/')
[ -z "$CARGO_VERSION" ] && { echo "cannot read version from Cargo.toml" >&2; exit 1; }
if [ "$CARGO_VERSION" != "$EXPECTED" ]; then
  echo "version mismatch: tag=$TAG_VERSION cargo=$CARGO_VERSION" >&2
  exit 1
fi

echo "$EXPECTED"
