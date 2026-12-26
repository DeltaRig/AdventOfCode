#!/bin/bash
# Advent of code 2026
# Daniela Rigoli

c="roygbv"
pos=0
t=0

# mapping of colors to their indices
declare -A idx
for ((i=0; i<${#c}; i++)); do
    idx["${c:$i:1}"]=$i
done

line=$(<inputMy.txt)

for ((i=0; i<${#line}; i++)); do
    char="${line:$i:1}"

    next=${idx[$char]}
    d=$(( (next - pos + 6) % 6 ))

    # if d is 0, it means we are already at the correct position, so we need to move 6 steps to complete a full cycle.
    ((d == 0)) && d=6

    ((t+=d))
    pos=$next
done

echo "Waypoint Part 1: $t"