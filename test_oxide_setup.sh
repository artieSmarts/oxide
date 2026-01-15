#!/bin/bash
# Run oxide and capture output
cd /Users/nftawes/AI/oxide
./target/debug/oxide &gt; oxide_run.log 2&gt;&amp;1 &amp;
OXIDE_PID=$!
echo "Started oxide with PID: $OXIDE_PID"

# Wait a few seconds
sleep 3

# Check if setup file was created
if [ -f ~/.oxide/setup_complete ]; then
    echo "❌ FAIL: setup_complete file was created prematurely!"
    cat ~/.oxide/setup_complete
else
    echo "✅ PASS: setup_complete file NOT created (correct behavior)"
fi

# Show first 30 lines of output
echo ""
echo "=== First 30 lines of oxide output ==="
head -30 oxide_run.log

# Cleanup
kill $OXIDE_PID 2&gt;/dev/null || true
wait $OXIDE_PID 2&gt;/dev/null || true
