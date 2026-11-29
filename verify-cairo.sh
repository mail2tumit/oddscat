#!/usr/bin/env bash
# Human-side verification for KuroMini Cairo rendering.
# Runs the app, prints verification steps, leaves window up for human inspection.
# Caller (mise) will kill it after.

set -euo pipefail

echo "[verify-cairo] Cairo rendering human-side verification"
echo "1) Build:"
cargo build

echo "2) Session type:"
echo "$XDG_SESSION_TYPE"

echo "3) Launch app in background:"
./target/debug/kuro-mini &
KURO_PID=$!

echo "4) Sleep 2s for window to map..."
sleep 2

echo "5) Window present (_NET_CLIENT_LIST):"
xprop -root _NET_CLIENT_LIST

echo "6) Confirm ARGB true alpha reported at startup (look for 'ARGB true alpha' above)"

echo "7) Waiting for human to verify (30s)..."
echo "   - Cat window should appear on desktop"
echo "   - Drag with left mouse button should work"
echo "   - Esc key or X button should close"
sleep 30

echo "8) Kill app:"
kill $KURO_PID 2>/dev/null || true
wait $KURO_PID 2>/dev/null || true
pkill -x kuro-mini 2>/dev/null || true

echo "[verify-cairo] Done — human: confirm cat window appears, drag works, Esc/X closes"