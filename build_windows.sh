#!/bin/bash
# x86_64-w64-mingw32-gcc c/windows-bind.c -o c/windows-bind.o -c
# x86_64-w64-mingw32-ar rcs c/libwindows-bind.a c/windows-bind.o
echo "$1"
# if [ "$1" = "interactive" ]; then
cargo build  --bin interactive --features interactive --release --target=x86_64-pc-windows-gnu --verbose --no-default-features 2> windows_build.log
# else
cargo build --release --target=x86_64-pc-windows-gnu --verbose --no-default-features 2> windows_build_interactive.log
# fi
mv target/x86_64-pc-windows-gnu/release/main.exe ./
mv target/x86_64-pc-windows-gnu/release/interactive.exe ./
zip windows.zip windows_build.log
zip windows.zip windows_build_interactive.log 
zip windows.zip main.exe
zip windows.zip interactive.exe 
zip windows.zip data -r
rm *.exe
rm windows_build.log 
rm windows_build_interactive.log 
if [ -f "/shared/roguelike_win.zip" ]; then
  rm /shared/roguelike_win.zip
fi
mv windows.zip /shared/roguelike_win.zip
