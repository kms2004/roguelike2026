#!/bin/bash
# x86_64-w64-mingw32-gcc c/windows-bind.c -o c/windows-bind.o -c
# x86_64-w64-mingw32-ar rcs c/libwindows-bind.a c/windows-bind.o
echo "$1"
if [ "$1" = "interactive" ]; then
cargo build  --bin interactive --features interactive --release --target=x86_64-pc-windows-gnu --verbose
else
cargo build --release --target=x86_64-pc-windows-gnu --verbose
fi
