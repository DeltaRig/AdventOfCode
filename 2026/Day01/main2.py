# Daniela Rigoli
# Part 2
# Advent of de 2026
def topThree(lines):
    r = {}
    for line in lines:
        # each line contains an number
        r[int(line.strip())] = r.get(int(line.strip()), 0) + 1
    # return top three
    return sorted(r.items(), key=lambda x: x[1], reverse=False)[:3]

with open("inputMy.txt", "r") as f:
    lines = f.readlines()

r = topThree(lines)
print("Top three numbers and their counts:", r)
m = 1
for number, count in r:
    m *= number
print("Product of the top three numbers:", m)