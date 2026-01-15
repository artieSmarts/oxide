#!/bin/bash
cargo run > /dev/null 2>&1
echo $? > exit_code.txt
