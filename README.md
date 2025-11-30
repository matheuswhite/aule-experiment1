# Experiment 1 of aulë-rs

This experiment compares execution time between the micro:bit v1 and v2. The micro:bit v1 features a Cortex-M0 (without FPU) running at 16 MHz, while the micro:bit v2 has a Cortex-M4 (with FPU) running at 64 MHz. Given that the v2's clock speed is 4× faster and includes FPU support, we expect significantly better performance—approximately 4× improvement from clock speed alone, plus additional gains from FPU efficiency.

## Running the Experiment

To run the experiment, ensure the board is connected via USB, then execute the appropriate command:

**For micro:bit v1:**

```sh
./run.sh v1
```

**For micro:bit v2:**

```sh
./run.sh v2
```

## Results

### Experimental Results

The execution time measurements reveal a significant performance difference between the two micro:bit versions:

- **Micro:bit v1:** mean (143.6727 µs) stddev (1.5300078 µs)
- **Micro:bit v2:** mean (0.0485 µs) stddev (0.21483132 µs)

The micro:bit v2 demonstrates approximately **2,962× faster execution** compared to the v1 (143.6727 / 0.0485 ≈ 2,962). This dramatic improvement exceeds the expected 4× gain from clock speed alone, indicating substantial benefits from the Cortex-M4's FPU and architectural enhancements. The v1 shows consistent performance with low variance (stddev: 1.5300078 µs), while the v2's extremely short execution time results in relatively higher variance (stddev: 0.21483132 µs), though the absolute deviation remains minimal.
