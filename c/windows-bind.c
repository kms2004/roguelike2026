#include "windows-bind.h"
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
