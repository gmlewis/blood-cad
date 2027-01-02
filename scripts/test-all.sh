#!/bin/sh
# Fast regression gate (< 5 s once the kernel bridge is built):
# workspace typecheck plus the critical pure-math, sketch, URDF, renderer, kernel-solid and
# component-compile unit tests. Long/examples/studio/gear tests live in scripts/test-full.sh
# and run only in the Linux GitHub Actions workflow.
set -eu

repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$repo"

if [ ! -f pkg/kernel/vendor/lib/libbloodcad_kernel.a ]; then
    echo "kernel bridge not built: run ./scripts/build-kernel.sh first" >&2
    exit 1
fi

blood check
blood lint
blood test pkg/geom pkg/sketch pkg/step pkg/collision pkg/motion pkg/common pkg/standards pkg/sensors pkg/step_common pkg/jsondoc pkg/mechanisms pkg/urdf pkg/view pkg/brep pkg/cad pkg/cli pkg/kernel pkg/fasteners pkg/profiles templates/starter tools/step-stats tools/validate-step tools/schema-test
