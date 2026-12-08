#!/bin/sh
: "${SDKTARGETSYSROOT:?source the SDK environment-setup script first}"
exec aarch64-poky-linux-gcc --sysroot="$SDKTARGETSYSROOT" "$@"
