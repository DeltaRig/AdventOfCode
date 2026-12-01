// Daniela Rigoli November 2026
// Advent of Code 2022 - Day 13
// https://adventofcode.com/2022/day/13
// Usage: go run main.go <part>


package main

import (
	"encoding/json"
	"fmt"
	"os"
	"strings"
)

// correct 1
// equal 0
// wrong -1
func compare(left, right any) int {
	// Both values are integers
	lInt, lIsInt := left.(float64)
	rInt, rIsInt := right.(float64)

	if lIsInt && rIsInt {
		if lInt < rInt {
			return -1
		}
		if lInt > rInt {
			return 1
		}
		return 0
	}

	// Convert integers to singleton lists when types differ
	if lIsInt {
		left = []any{left}
	}
	if rIsInt {
		right = []any{right}
	}

	lList := left.([]any)
	rList := right.([]any)

	// Compare corresponding elements
	for i := 0; i < len(lList) && i < len(rList); i++ {
		result := compare(lList[i], rList[i])
		if result != 0 {
			return result
		}
	}

	// If all elements match, shorter list comes first
	if len(lList) < len(rList) {
		return -1
	}
	if len(lList) > len(rList) {
		return 1
	}
	return 0
}

func main() {
	// read entire file
	data, err := os.ReadFile("input.txt")
	if err != nil {
		panic(err)
	}
	toGetAllArgs := os.Args[1:]
	typeSim := toGetAllArgs[0]

	
	pairs := strings.Split(strings.TrimSpace(string(data)), "\n\n")
	total := 0

	for i, pair := range pairs {
		lines := strings.Split(pair, "\n")

		var left, right any

		if err := json.Unmarshal([]byte(lines[0]), &left); err != nil {
			panic(err)
		}
		if err := json.Unmarshal([]byte(lines[1]), &right); err != nil {
			panic(err)
		}

		if typeSim == "1" {

			if compare(left, right) == -1 {
				total += i + 1
			}
		} else {
			// write here compare part 2
		}
	}

	fmt.Println(total)
}
