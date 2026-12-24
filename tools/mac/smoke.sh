#!/bin/bash
# Runs the built app on a real Mac desktop, uses it with the mouse and keeps pictures of every step.
app="$1"; out="$2"; mkdir -p "$out"; here="$(cd "$(dirname "$0")" && pwd)"
swiftc -O "$here/mouse.swift" -o /tmp/mouse & swiftc -O "$here/windows.swift" -o /tmp/windows; wait
data="$HOME/Library/Application Support/io.github.iamreyansh.keyledge"; mkdir -p "$data"
echo '{"welcomed":true,"prefs":{"sound":0}}' > "$data/store.json"
shot() { sleep "${2:-1.2}"; screencapture -x "$out/$1.png"; }
bad=0; check() { if [ "$2" = "$3" ]; then echo "PASS $1"; else echo "FAIL $1: expected '$3', got '$2'"; bad=1; fi; }
echo "" > /tmp/kl.txt; open -a TextEdit /tmp/kl.txt; sleep 4
KEYLEDGE_LOG=1 "$app/Contents/MacOS/keyledge" > "$out/stdout.txt" 2>&1 & pid=$!
sleep 7; /tmp/windows | tee "$out/windows.txt"; shot 1-start
front() { /tmp/windows | sed -n 's/^front: \(.*\) screen:.*/\1/p'; }
W=$(/tmp/windows | sed -n 's/.*screen: ([0-9.-]*, [0-9.-]*, \([0-9]*\).*/\1/p'); mid=$((W / 2))
check "starts without taking focus" "$(front)" "TextEdit"
/tmp/mouse move $mid 12; shot 2-hover
/tmp/mouse click $mid 12; shot 3-open
check "clicking the notch keeps the app in front" "$(front)" "TextEdit"
/tmp/mouse move $mid 700; shot 4-left 2
osascript -e 'tell application "System Events" to key code 2 using {control down, option down}'; shot 5-deck-toggled
osascript -e 'tell application "System Events" to key code 2 using {control down, option down}'; shot 6-deck-back
printf 'copied by the test' | pbcopy; shot 7-clipboard 2
check "clipboard text reached the board" "$(grep -c 'copied by the test' "$data/board/copied.json" 2>/dev/null)" "1"
check "deck saved with apps" "$(python3 -c "import json;print(len(json.load(open('$data/store.json'))['decks']['list'][0]['items']))")" "12"
sleep 5; top -l 2 -s 5 -pid $pid -stats pid,cpu,mem | tail -1 | tee "$out/top.txt"
ps -axo rss,comm | grep -iE "keyledge|WebKit" | tee "$out/memory.txt"
check "still running" "$(kill -0 $pid 2>/dev/null && echo yes)" "yes"
cp "$TMPDIR/keyledge.log" "$out/" 2>/dev/null; cat "$TMPDIR/keyledge.log" 2>/dev/null | tail -40
kill $pid; exit $bad
