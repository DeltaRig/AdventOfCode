# Advent of code 2026
# Daniela Rigoli
from collections import Counter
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

def waypoint2(disp):
    global c
    pos = 0
    t = 0

    while sum(disp.values()) > 0:
        d = 6

        # Start from the color where the robot is
        b = c[pos]

        # the best one will be the one with the highest count
        # but if there are none, we will go to the previous color in the sequence
        while disp[b] <= 0:
            pos_busca = (c.index(b) - 1) % 6
            b = c[pos_busca]
            d -= 1
        # move
        t += d
        pos = (pos + d) % 6
        disp[b] -= 1

    return t

def count(line):
    return Counter(line.strip())

# read input
with open("inputMy.txt", "r") as f:
    lines = f.readlines()

r = waypoint1(lines[0].strip())
print("Waypoint part 1:", r)

r = waypoint2(count(lines[0].strip()))
print("Waypoint part 2:", r)