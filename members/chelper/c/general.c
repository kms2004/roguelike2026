#include <limits.h>
#include <stdlib.h>
#include <time.h>

void ext_random_init() { srand(time(NULL)); }

int ext_random() { return rand(); }

int ext_random_chance(float chance) { return (float)rand()/INT_MAX > chance; }
