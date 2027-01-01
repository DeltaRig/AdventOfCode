# Advent of code 2026
# Daniela Rigoli
from collections import Counter
import time

c = "roygbv" 

idx = {char: i for i, char in enumerate(c)} # mapping each char

def waypoint1(ins):
    global idx
    pos = 0
    t = 0

    for i in ins:
        n = idx[i]
        d = (n - pos) % 6

        if d == 0:
            d = 6
        t += d
        pos = (pos + d) % 6

    return t

def waypoint2(ins):
    disp = count(ins)
    c = "rvbgyo"
    pos = 0
    t = 0
    remaining = len(ins)

    while remaining > 0:
        for d in range(1, 7):
            target = (pos - d) % 6
            color = c[target]

            if disp[color] > 0:
                t += d
                pos = target
                disp[color] -= 1
                remaining -= 1
                break

    return t

def waypoint2Sorting(ins):
    # sort the colors by order in variable c
    sorted_colors = sorted(ins, key="rvbgyo".index)
    return waypoint1(sorted_colors)
    

def count(line):
    return Counter(line.strip())

# read input
with open("inputMy.txt", "r") as f:
    lines = f.readlines()

r = waypoint1(lines[0].strip())
print("Waypoint part 1:", r)

start = time.time()
r = waypoint2(lines[0].strip())
end = time.time()
print("Waypoint part 2:", r)
print("Dict Execution time:", end - start)

start = time.time()
r = waypoint2Sorting(lines[0].strip())
end = time.time()
print("Waypoint part 2 sorting:", r)
print("Sorting Execution time:", end - start)

