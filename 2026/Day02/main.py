# Advent of code 2026
# Daniela Rigoli
from collections import Counter
c = "roygbv"

def waypoint1(ins):
    global c
    pos = 0
    t = 0

    for i in ins:
        d = 1

        while c[(pos + d) % 6] != i:
            d += 1

        t += d
        pos = (pos + d) % 6

    return t

def waypoint2(disp):
    global c
    pos = 0
    t = 0

    while sum(disp.values()) > 0:
        d = 6

        # Começa pela cor onde o robô está
        b = c[pos]

        # Procura a melhor instrução disponível
        while disp[b] <= 0:
            pos_busca = (c.index(b) - 1) % 6
            b = c[pos_busca]
            d -= 1

        # Executa o movimento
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