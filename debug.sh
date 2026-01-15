#!/bin/bash
echo "Starting debug run..." > debug_run.log
cargo run >> debug_run.log 2>&1
echo "Debug run complete. Exit code: $?" >> debug_run.log
