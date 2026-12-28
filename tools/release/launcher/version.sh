#!/bin/bash
# Prints the version of the launcher, which has one of its own.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/../../.."
version=$(sed -n '/^\[package\]/,/^\[/ s/^version = "\([0-9.]*\)"$/\1/p' launcher/Cargo.toml)
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "no version in launcher/Cargo.toml" >&2; exit 1; }
echo "$version"
