#!/bin/sh
# Convenience wrapper mirroring the MoonBit sibling repos' root run-example.sh.
exec "$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)/examples/run-example.sh" "$@"
