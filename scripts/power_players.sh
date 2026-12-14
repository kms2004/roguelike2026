#/bin/bash
#./build_tester.sh 2>> /dev/null
./game_tester base/player_human base/player_dwarf -r=1000 --oneline
./game_tester base/player_human base/player_elf -r=1000 --oneline
./game_tester base/player_dwarf base/player_elf -r=1000 --oneline


