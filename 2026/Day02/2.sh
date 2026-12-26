#!/bin/bash
# Advent of code 2026
# Daniela Rigoli
file="inputMy.txt"
c="roygbv"
pos=0
t=0

# mapping of colors to their indices
declare -A idx
for ((i=0; i<${#c}; i++)); do
    idx["${c:$i:1}"]=$i
done

line=$(<$file)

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

## Part 2
# counter
declare -A disp
for ((i=0; i<${#line}; i++)); do
    char="${line:$i:1}"
    ((disp[$char]++))
done

pos=0
t=0
total=${#line}
while (( total > 0 )); do
    d=6
    b="${c:$pos:1}"
    while (( ${disp[$b]:-0} <= 0 )); do
        pb=$(( (idx[$b] - 1 + 6) % 6 )) # Shell has negative module
        b="${c:$pb:1}" # get the element
        ((d--))
    done
    
    ((t+=d))
    pos=$(( (pos+d) % 6 ))
    ((disp[$b]--))
    ((total--))
done
echo "Waypoint Part 2: $t"