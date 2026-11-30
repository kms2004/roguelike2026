#!/bin/bash
# x86_64-w64-mingw32-gcc c/windows-bind.c -o c/windows-bind.o -c
# x86_64-w64-mingw32-ar rcs c/libwindows-bind.a c/windows-bind.o
cargo build --release --target=aarch64-linux-android --verbose
