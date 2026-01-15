#!/bin/bash
# Script to run the binary under lldb and capture crash info
lldb -b \
  -o "run" \
  -o "bt" \
  -o "quit" \
  ./target/debug/generate_existence_id
