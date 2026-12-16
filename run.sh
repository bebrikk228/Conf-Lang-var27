#!/usr/bin/env bash
set -euo pipefail

cmd="${1:-}"
if [ "$cmd" = "build" ]; then
  cargo build --release
elif [ "$cmd" = "test" ]; then
  cargo test
else
  cargo run -- "$@"
fi