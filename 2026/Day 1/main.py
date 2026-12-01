# Daniela Rigoli
# Part 2
# Advent of de 2026
def count(lines):
    r = {}
    for line in lines:
        # each line contains an number
        r[int(line.strip())] = r.get(int(line.strip()), 0) + 1
    # return top three
    return r

with open("input.txt", "r") as f:
    lines = f.readlines()

r = count(lines)
topThree = sorted(r.items(), key=lambda x: x[1], reverse=False)[:3]
print("Top three numbers and their counts:", topThree)
m = 1
for number, count in topThree:
    m *= number
print("Product of the top three numbers:", m)

# part 2: find the three numbers with the lowest counts and multiply them together.
lowestThree = sorted(r.items(), key=lambda x: x[1], reverse=False)[:3]
print("Three numbers with the lowest counts:", lowestThree)
m = 1
for number, count in lowestThree:
    m *= number
print("Product of the three numbers with the lowest counts:", m)
