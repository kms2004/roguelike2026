#include<termios.h>
#include<unistd.h>
#include "termios-bind.h"


void disable_canonical_mode() {
  struct termios old_tio, new_tio;
  tcgetattr(STDIN_FILENO,&old_tio);
  new_tio=old_tio;
  new_tio.c_lflag&=(~ICANON&~ECHO);
  tcsetattr(STDIN_FILENO,TCSANOW,&new_tio);
}
