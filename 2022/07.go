package main

import (
	"fmt"
	"os"
	"strings"
)

type node struct {
	name     string
	size     string
	parent   *node
	children []*node
}

func main() {
	input, err := os.ReadFile("07.input.txt")
	if err != nil {
		panic(err)
	}

	lines := strings.Split(string(input), "\n")

	// build filetree
	root := node{name: "/"}
	filetreeIndex := map[string]*node{
		"/": &root,
	}

	var cwd *node
	var stdout [][]string
	for lineIdx := 0; lineIdx < len(lines); lineIdx++ {
		line := lines[lineIdx]
		lineParts := strings.Split(line, " ")
		fmt.Printf("%v\n", lineParts)

		if lineParts[0] == "$" {
			// reset output
			stdout = stdout[:0]

			// handle command
			switch cmd := lineParts[1]; cmd {
			case "cd":
				cwd = lineParts[2]
			case "ls":
				nextLine := lines[lineIdx+1]
				nextLineParts := strings.Split(nextLine, " ")
				for nextLineParts[0] != "$" {
					stdout = append(stdout, nextLineParts)
					lineIdx += 1

					if lineIdx >= len(lines)-1 {
						break
					}

					nextLine = lines[lineIdx+1]
					nextLineParts = strings.Split(nextLine, " ")
				}

			default:
				fmt.Printf("unsupported command: %s\n", cmd)
			}
		}

		fmt.Println("cwd: ", cwd)
		fmt.Println("stdout: ", stdout)
		fmt.Println("===")
		if len(stdout) > 0 {
			for _, stdLine := range stdout {
				dirOrSize := stdLine[0]
				name := stdLine[1]
				var newNode node

				if dirOrSize == "dir" {
					// dir dirname
					newNode = node{parent: &root}
				} else {
					// size filename
					newNode = node{size: dirOrSize, parent: rootPts}
				}
				root.children = append(root.children, &newNode)
			}

		}
	}

	// a
}
