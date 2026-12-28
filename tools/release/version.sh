#!/bin/bash
# Prints the version, from the root Cargo.toml.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/../.."
version=$(sed -n '/^\[workspace\.package\]/,/^\[/ s/^version = "\([0-9a-z.-]*\)"$/\1/p' Cargo.toml)
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+(-rc[0-9]+)?$ ]] || { echo "no version in Cargo.toml" >&2; exit 1; }
echo "$version"
