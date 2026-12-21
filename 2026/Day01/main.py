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

def multiply(numbers):
    m = 1
    for number in numbers:
        m *= number
    return m

with open("input.txt", "r") as f:
    lines = f.readlines()

r = count(lines)
r = sorted(r.items(), key=lambda x: x[1], reverse=False)
topThree = r[:3]
print("Top three numbers and their counts:", topThree)
m = multiply([number for number, count in topThree])
print("Product of the top three numbers:", m)

# part 2: find the three numbers with the lowest counts and multiply them together.
lowestThree = r[-3:]
print("Three numbers with the lowest counts:", lowestThree)
m = multiply([number for number, count in lowestThree])
print("Product of the three numbers with the lowest counts:", m)
