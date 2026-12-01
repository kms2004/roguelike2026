####

### Supported OSes
  I'm mainly testing this project on Linux (7.3.6-arch1-1 as of writing) on Arch Linux x86_64.
  Windows builds are run on Windows 10 vm.
  ~~MacOs builds are run on MacOs Lion~~

### Cargo features overview
#### interactive
  Special mode for testing the game.
  Enables the DEBUG tab
#### alternative_screen
  Enables sending Xterm codes to launch game in an alternative screen, thus preserving terminal history.

  During testing Windows builds it seems that it launched the game in alt screen by default.
  I'm not using Windows on daily, so I will have t research how it works if troubles arise with that.

  

### Troubleshooting
### Windows displays ANSI codes ([40m...) en masse instead of a game.
Run following line to enable proper codes parsing.
```
reg add HKCU\Console /v VirtualTerminalLevel /t REG_DWORD /d 1 /f-
```
