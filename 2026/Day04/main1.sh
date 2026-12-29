#!/usr/bin/env bash
# Daniela Rigoli
# 2026 AoC Day 04

isValid() {
    local s=$1
    local k=$2
    local groups=()

    for ((i=0; i<${#s}; i++)); do
        char="${s:$i:1}"
        group=$((i%k)) # is required repeat in same mod

        # Ignore '?'
        if [[ "$char" != "?" ]]; then
            # If this group has not been seen before, add it to the groups array.
            if [[ -z "${groups[$group]}" ]]; then # -z condition checks if the variable is zero length (empty)
                groups[$group]="$char"
            elif [[ "${groups[$group]}" != "$char" ]]; then
                # If this group has been seen before, but with a different character,
                # then this is not a valid grouping.
                return 1
            fi
        fi
        done
}

# O()
best() {
    local s=$1
    for ((k=1; k<=${#s}; k++)); do
        if isValid "$s" "$k"; then
            echo "$k"
            return
        fi
    done
}

c=0

while IFS= read -r line; do
    r=$(best "$line")
    #echo "$r line: $line"
    c=$((c + r))
done < inputMy.txt
echo "Total instructions part 1: $c"

#part2=$(tr -d '\n' < inputMy.txt)
#echo "Total instructions part 2: $(best "$part2")"
