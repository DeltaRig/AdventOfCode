# Advent of code 2026
# Daniela Rigoli

def waypoint(ins):
    c = "roygbv"
    pos = 0
    t = 0

    for i in ins:
        d = 1

        while c[(pos + d) % 6] != i:
            d += 1

        t += d
        pos = (pos + d) % 6

    return t


# read input
with open("inputMy.txt", "r") as f:
    lines = f.readlines()

r = waypoint(lines[0].strip())
print("Waypoint:", r)