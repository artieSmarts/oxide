#!/bin/bash
echo "Starting panic run..." > panic_log.txt
cargo run >> panic_log.txt 2>&1
echo "Panic run complete. Exit code: $?" >> panic_log.txt
