#include "windows-bind.h"
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <windows.h>
void disable_canonical_mode() {
  DWORD mode;
  HANDLE console = GetStdHandle(STD_INPUT_HANDLE);

  GetConsoleMode(console, &mode);
  SetConsoleMode(console, mode & ~ENABLE_LINE_INPUT & ~ENABLE_ECHO_INPUT
                          );
                            // &  ~ENABLE_WRAP_AT_EOL_OUTPUT );
}
void enable_canonical_mode() {
  DWORD mode;
  HANDLE console = GetStdHandle(STD_INPUT_HANDLE);

  GetConsoleMode(console, &mode);
  SetConsoleMode(console, mode | ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT);
  // & ENABLE_WRAP_AT_EOL_OUTPUT );
}

void signalHandler(int signr) {
  printf("\033[?1049l");
  enable_canonical_mode();
  exit(signr);
}

void handle_sigint() {
  signal(SIGINT,signalHandler);
}
