# Benchmarks

Run `cargo bench --locked -p rlearningruby --bench discounted_returns`. The Rust benchmark measures a CPU `f64` return calculation including allocation and disposal of its output. It reuses the input and excludes Ruby conversion and Vulkan transfers. After three warmups per length it records 21 samples. Each sample averages over repeated calls and the report gives its median in nanoseconds per call. `RLEARNING_BENCH_MODE=smoke` runs three single-call samples to check execution.

| Episode length | Calls per sample | Initial median |
| --- | --- | --- |
| 1,024 | 1,024 | 1.602 µs |
| 65,536 | 16 | 102.301 µs |

Initial measurement on 2026-12-08 with rustc 1.100.1 in a shared Linux x86_64 environment reporting an AMD EPYC 9V45 processor. Timing varies with runner load. [Raw samples](benchmark-baseline-0.0.1.jsonl)

CI uploads the JSON Lines report and runner/toolchain metadata. For changes, compare full measurements on the same runner, using the same Rust build, sizes and allocation boundaries. Record Ruby-call overhead, collection-throughput, Vulkan transfers, and learning return across fixed seeds as those features become available.

## Po polsku

Benchmark mierzy obliczenia Rust na CPU z alokacją wyniku. Na podanym środowisku mediana wyniosła 1,602 µs dla 1 024 nagród i 102,301 µs dla 65 536 nagród. Plik JSONL zawiera surowe próbki. Czas granicy Ruby i transfery Vulkan będą mierzone osobno.

## Diagnostic executables

The AppImage and EXE run the two gems together. Their `benchmark` command first checks compatibility, then emits 21 samples after three warmups for a 1,024-element vector. CPU reward-to-go includes the Ruby/Rust call. The NeuralRuby round-trip measurement includes the tensor read, the Rust return calculation, the upload and final read. The JSON report records the gem versions and the Vulkan device and mode. Compare equivalent hardware or software backends.

Pakiety AppImage i EXE raportują czas wywołania z Ruby na CPU oraz czas adaptera z odczytem i zapisem tensora. Porównuj wyniki z tym samym urządzeniem i trybem Vulkan.
