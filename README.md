# Advent of Code 2024

My Rust solutions to [Advent of Code 2024](https://adventofcode.com/2024), days 1 to 25.
Each day is its own Cargo crate in `dayNN/`.

## Run
Puzzle inputs are not committed ([Advent of Code asks not to share them](https://adventofcode.com/2024/about)). Save yours as `dayNN/src/input.txt`, then:
```sh
cd day01
cargo run --release
```

## Performance
Day 20 part 2 and days 21 to 25 are estimates: timed on generated inputs of the real size (141×141 track, 2,200 buyers, 520-computer network, 45-bit adder, 500 schematics), median of 7 runs.
### Day 1

````
---------------
part1 : 152.00µs
part2 : 258.50µs
---------------
````
### Day 2

````
---------------
part1 : 419.10µs
part2 : 796.20µs
---------------
````
### Day 3

````
---------------
part1 : 759.00µs
part2 : 1.07ms
---------------
````

### Day 4
````
---------------
part1 : 270.40µs
part2 : 167.50µs
---------------
````

### Day 5
````
---------------
part1 : 951.00µs
part2 : 786.40µs
---------------
````
### Day 6
````
---------------
part1 : 760.40µs
````

### Day 7
````
---------------
part1 : 506.10µs
part2 : 644.10µs
---------------
````

### Day 8
````
---------------
part1 : 436.30µs
part2 : 180.50µs
---------------
````

### Day 9
````
---------------
part1 : 1.28ms
part2 : 187.00ms
---------------
````

### Day 10
````
---------------
part1 : 106.20µs
part2 : 66.80µs
---------------
````

### Day 11
````
---------------
part1 : 458.10µs
part2 : 5.34ms
---------------
````

### Day 12
````
---------------
part1 : 695.10µs
part2 : 760.50µs
---------------
````
### Day 13
````
---------------
part1 : 83.20µs
part2 : 60.90µs
---------------
````

### Day 14
````
---------------
part1 : 52.60µs
part2 : 83.02ms
---------------
````

### Day 15
````
---------------
part1 : 666.80µs
part2 : 732.20µs
---------------
````

### Day 16
````
---------------
part1 : 2.35ms
part2 : 214.30ms
---------------
````

### Day 18
````
---------------
part1 : 161.20µs
part2 : 438.90µs
---------------
````

### Day 19
````
---------------
part1 : 6.56ms
part2 : 9.97ms
---------------
````
### Day 20
````
---------------
part1 : 732.90µs
part2 : 44.14ms (estimated)
---------------
````
### Day 21 (estimated)
````
---------------
part1 : 28.50µs
part2 : 134.00µs
---------------
````
### Day 22 (estimated)
````
---------------
part1 : 8.46ms
part2 : 26.74ms
---------------
````
### Day 23 (estimated)
````
---------------
part1 : 1.57ms
part2 : 4.14ms
---------------
````
### Day 24 (estimated)
````
---------------
part1 : 104.70µs
part2 : 86.60µs
---------------
````
### Day 25 (estimated)
````
---------------
part1 : 53.30µs
---------------
````
