#!/bin/bash
# Runs the built app on a real Mac desktop, uses it with the mouse and keeps pictures of every step.
app="$1"; out="$2"; mkdir -p "$out"; here="$(cd "$(dirname "$0")" && pwd)"
swiftc -O "$here/mouse.swift" -o /tmp/mouse & swiftc -O "$here/windows.swift" -o /tmp/windows; wait
data="$HOME/Library/Application Support/io.github.iamreyansh.keyledge"
bad=0; check() { if [ "$2" = "$3" ]; then echo "PASS $1"; else echo "FAIL $1: expected '$3', got '$2'"; bad=1; fi; }
shot() { sleep "${2:-1.2}"; screencapture -x "$out/$1.png"; }
front() { /tmp/windows | sed -n 's/^front: \(.*\) screen:.*/\1/p'; }
doc() { osascript -e 'tell application "System Events" to get value of text area 1 of scroll area 1 of window 1 of process "TextEdit"' 2>&1; }
key() { osascript -e "tell application \"System Events\" to $1"; }
same() { cmp -s "$out/$1.png" "$out/$2.png" && echo same || echo different; }
start() { KEYLEDGE_LOG=1 "$app/Contents/MacOS/keyledge" >> "$out/stdout.txt" 2>&1 & pid=$!; }
log="${TMPDIR:-/tmp}/keyledge.log"; rm -f "$log"
defaults write com.apple.universalaccess reduceMotion -bool false 2>/dev/null; defaults write -g NSAutomaticCapitalizationEnabled -bool false
echo "reduced motion: $(defaults read com.apple.universalaccess reduceMotion 2>&1 | tail -1), temp: $TMPDIR"
: > /tmp/kl.txt; open -a TextEdit /tmp/kl.txt; sleep 3

echo "== First start"
rm -rf "$data"; start; sleep 15; shot a-welcome 0; /tmp/windows; cat "$log"
check "welcome tour is in front" "$(front)" "Keyledge"
check "deck made for a new user" "$(python3 -c "import json;print(len(json.load(open('$data/store.json'))['decks']['list'][0]['items']) > 5)")" "True"
python3 -c "import json;print([i['label'] for i in json.load(open('$data/store.json'))['decks']['list'][0]['items']])"
kill $pid; sleep 1

echo "== Known deck"
k() { echo "{\"id\":\"$1\",\"label\":\"$1\",\"icon\":\"zap\",\"col\":\"plain\",\"t\":\"$2\",\"v\":$3}"; }
echo "{\"welcomed\":true,\"prefs\":{\"sound\":0},\"decks\":{\"cur\":0,\"list\":[{\"id\":\"x\",\"name\":\"Main\",\"cols\":2,\"size\":\"m\",\"items\":[$(k Type text '"héllo 👋 ok"'),$(k Upper keys '"Cmd+A"'),$(k Calc app '"/System/Applications/Calculator.app"'),$(k Vol dial null),$(k Mic mic null),$(k Snip keys '"Cmd+Shift+5"')]}]}}" > "$data/store.json"
open -a TextEdit; start; sleep 5; /tmp/windows | tee "$out/windows.txt"
W=$(/tmp/windows | sed -n 's/.*screen: ([0-9.-]*, [0-9.-]*, \([0-9]*\).*/\1/p'); mid=$((W / 2)); L=$((W - 188)); R=$((W - 89))
check "starts without taking focus" "$(front)" "TextEdit"
/tmp/mouse move $mid 400; shot b-start 0
/tmp/mouse move $mid 12; shot c-hover
/tmp/mouse click $mid 12; shot d-open
check "clicking the notch keeps the app in front" "$(front)" "TextEdit"
/tmp/mouse move $mid 650; shot e-closed 2.5
screencapture -x -R $((mid - 300)),0,300,200 "$out/n1.png"; /tmp/mouse move $((mid + 5)) 655; sleep 1; screencapture -x -R $((mid - 300)),0,300,200 "$out/n2.png"
/tmp/mouse click $L 171; sleep 1.5; shot f-typed 0
check "deck key types text in the app in front" "$(doc)" "héllo 👋 ok"
/tmp/mouse click $R 171; sleep 1; key 'keystroke "X"'; sleep 1
check "deck key presses Cmd+A" "$(doc)" "X"
v0=$(osascript -e 'output volume of (get volume settings)'); osascript -e 'set volume output volume 40'; sleep 1; shot g-volume 0; echo "volume before $v0"
/tmp/mouse click $L 270; sleep 4; shot h-calculator 0
check "deck key opens an app" "$(front)" "Calculator"
osascript -e 'quit app "Calculator"'; open -a TextEdit; sleep 1

echo "== Board"
printf 'copied by the test' | pbcopy; sleep 2
check "copied text is saved" "$(grep -c 'copied by the test' "$data/board/copied.json" 2>/dev/null)" "1"
screencapture -c -R 0,0,200,150; sleep 2.5
check "copied picture is saved" "$(grep -c 'Picture.png' "$data/board/copied.json" 2>/dev/null)" "1"
swift -e 'import AppKit; let p = NSPasteboard.general; p.clearContents(); p.setString("secret-pass", forType: .string); p.setString("", forType: .init("org.nspasteboard.ConcealedType"))' ; sleep 2
check "password managers are skipped" "$(grep -c 'secret-pass' "$data/board/copied.json")" "0"
/tmp/mouse click 150 148; shot i-kept
/tmp/mouse click 267 148; sleep 1; key 'keystroke "my note"'; shot j-note
/tmp/mouse click 520 640; sleep 1; shot k-note-done 0; grep -o 'my note' "$data/store.json" | head -1
open -a TextEdit; sleep 1; key 'keystroke "Y"'; sleep .5; check "keyboard is back in the app" "$(doc)" "XY"

echo "== Shortcuts and windows"
key 'key code 2 using {control down, option down}'; shot l-deck-hidden 1.5
key 'key code 2 using {control down, option down}'; shot m-deck-back 1.5
key 'key code 45 using {control down, option down}'; sleep 1.5; shot n-notch-key 0
/tmp/mouse click $((mid + 325)) 27; shot o-settings 3; check "settings open in front" "$(front)" "Keyledge"
key 'key code 2 using {control down, option down}'; key 'key code 11 using {control down, option down}'; shot p-settings-clear 1.5
sleep 3; echo "cpu and memory at rest:"; top -l 2 -s 5 -pid $pid -stats pid,cpu,mem | tail -1
ps -axo rss,comm | grep -E "keyledge|WebKit" | grep -v grep | awk '{s+=$1} END {print int(s/1024) " MB with every helper"}'
check "still running" "$(kill -0 $pid 2>/dev/null && echo yes)" "yes"
cp "$log" "$out/" 2>/dev/null; tail -60 "$log"
kill $pid; osascript -e 'tell application "TextEdit" to quit saving no' >/dev/null 2>&1 & sleep 1; exit $bad
