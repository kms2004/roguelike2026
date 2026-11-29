#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include<termios.h>
#include<unistd.h>
#include "linux-bind.h"

void disable_canonical_mode() {
  struct termios tio;
  tcgetattr(STDIN_FILENO,&tio);
  tio.c_lflag&=(~ICANON&~ECHO);
  tcsetattr(STDIN_FILENO,TCSANOW,&tio);
}
void enable_canonical_mode() {
  struct termios tio;
  tcgetattr(STDIN_FILENO,&tio);
  tio.c_lflag|=(ICANON|ECHO);
  tcsetattr(STDIN_FILENO,TCSANOW,&tio);
}

void signalHandler(int signr) {
  printf("\033[?1049l");
  enable_canonical_mode();
  exit(signr);
}

void handle_sigkill() {
  signal(SIGINT,signalHandler);
}
