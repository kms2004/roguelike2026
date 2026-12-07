#!/bin/bash
cargo build --release --package game_tester
mv target/release/game_tester ./
