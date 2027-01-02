#!/bin/sh
# Convenience wrapper for running examples from the repository root.
exec "$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)/examples/run-example.sh" "$@"
