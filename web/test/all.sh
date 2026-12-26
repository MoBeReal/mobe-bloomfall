#!/bin/bash
# Every check in one go; prints one line each. Run from the game folder.
cd "$(dirname "$0")/.."
(timeout 590 node test/soak.js 3d > /tmp/s3.txt 2>&1 & timeout 590 node test/soak.js 2d > /tmp/s2.txt 2>&1 & (timeout 100 node test/trialui.js; timeout 100 node test/endless.js; timeout 110 node test/first.js /tmp/first.jpg; timeout 118 node test/lost.js /tmp/lost.jpg) > /tmp/s1.txt 2>&1 & wait) 2>/dev/null
timeout 118 node test/shots.js > /tmp/s4.txt 2>&1
node test/mine.js | grep FAIL; node test/stuck.js; timeout 118 node test/editor.js /tmp/ed | tail -1
head -c 400 /tmp/s3.txt; grep -v WebGL /tmp/s2.txt | tr '\n' ' '; echo; grep -hn "ERR\|errors\|Error\|resume same\|loss [45]" /tmp/s1.txt /tmp/s4.txt
