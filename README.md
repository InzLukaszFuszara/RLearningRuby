# RLearningRuby

RLearningRuby is the reinforcement learning module for NeuralRuby. Rust provides the public computational API. Users write Ruby scripts and call the Rust kernel through a native MRI Ruby extension.

Version `0.0.1` implements discounted returns for a complete episode on the CPU. The NeuralRuby tensor adapter, environments, replay buffers and model training are scheduled in the [roadmap](ROADMAP.md).

## Quick start

Use MRI Ruby 3.3 or later, Bundler, stable Rust, a C compiler, Make and libclang. No GPU is required for this version.

```sh
bundle install
bundle exec rake compile
bundle exec ruby -Ilib examples/discounted_returns.rb
```

```ruby
require 'rlearning_ruby'

RLearningRuby.discounted_returns([1, 2, 3], gamma: 0.5)
# => [2.75, 3.5, 3.0]
```

The method returns a new array in input order. `gamma:` must be finite and between 0 and 1 inclusive. Invalid numeric inputs raise `ArgumentError` and overflow raises `RangeError`. When using Rust, call `rlearningruby::discounted_returns(&[1.0, 2.0, 3.0], 0.5)` and handle `Result<Vec<f64>, ReturnError>`.

## Development

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
bundle exec rake test
bundle exec cucumber
bundle exec rubocop
reuse lint
cargo bench --locked -p rlearningruby --bench discounted_returns
```

- [Roadmap, mathematics and BDD outline](ROADMAP.md)
- [TorchRL source inventory](docs/torchrl-inventory.md)
- [Benchmark method and baseline](docs/benchmarks.md)
- [User manual](wiki/User-Manual.md) · [GitHub Wiki](https://github.com/InzLukaszFuszara/RLearningRuby/wiki)
- [GitHub Issues](https://github.com/InzLukaszFuszara/RLearningRuby/issues)

## NeuralRuby application and RLearningRuby releases

The integration uses the public NeuralRuby APIs for tensors, devices, neural networks, autograd and optimizers. Set `NEURALRUBY_EXECUTABLE` to the installed NeuralRuby AppImage on Linux or EXE on Windows. From a source checkout, use `cargo run --locked -p rlearningruby -- neuralruby-path` to resolve the path. To start the configured application, use `cargo run --locked -p rlearningruby -- neuralruby --` followed by arguments supported by your NeuralRuby release. Script execution through the application requires a published NeuralRuby entry point.

The planned RLearningRuby assets are `RLearningRuby-<version>-linux-x86_64.AppImage` and `RLearningRuby-<version>-windows-x86_64.exe`. Target previews at `0.7.0` and stable packages at `1.0.0`. [Release criteria](ROADMAP.md#rlearningruby-application-releases) · [RLearningRuby Releases](https://github.com/InzLukaszFuszara/RLearningRuby/releases)

## Licenses

Source code and executable examples use [GPL-3.0-only](LICENSES/GPL-3.0-only.txt). Original documentation uses [CC BY-SA 4.0](LICENSES/CC-BY-SA-4.0.txt). Attribute its reuse to RLearningRuby Contributors and indicate changes. [REUSE.toml](REUSE.toml) records SPDX metadata.

## Po polsku

RLearningRuby to moduł uczenia ze wzmocnieniem dla NeuralRuby. Publiczne API obliczeniowe jest w Rust. Użytkownik pisze skrypty w Ruby i wywołuje obliczenia przez natywne rozszerzenie MRI. Wersja `0.0.1` oblicza na CPU zdyskontowane zwroty pełnego epizodu. Przykład wyżej zwraca `[2.75, 3.5, 3.0]`. Do uruchomienia potrzebujesz MRI Ruby 3.3+, Bundlera, stabilnego Rust, kompilatora C, Make i libclang.

- [Instrukcja użytkownika po polsku](wiki/Podrecznik-uzytkownika.md)
- [Plan wersji, matematyka i scenariusze BDD](ROADMAP.md#po-polsku)
- [Polski opis inwentarza TorchRL](docs/torchrl-inventory.md#po-polsku)
- [Integracja i plan pakietów RLearningRuby](ROADMAP.md#integracja-i-wydania-aplikacji-rlearningruby)

Kod jest na licencji GPL-3.0-only, a oryginalna dokumentacja na CC BY-SA 4.0. Reguły REUSE oraz teksty licencji są dostępne powyżej.
