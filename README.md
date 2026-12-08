# RLearningRuby

RLearningRuby is the reinforcement learning module for NeuralRuby. Rust provides the public computational API. Users write Ruby scripts and call the Rust kernel through a native MRI Ruby extension.

Version `0.0.1` implements discounted returns for a complete episode on the CPU. The same RL operation accepts a NeuralRuby tensor through the Ruby adapter below. Environments, replay and model training are scheduled in the [roadmap](ROADMAP.md).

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
- [Release notes 0.0.1](docs/release-notes/0.0.1.md)
- [User manual](wiki/User-Manual.md) · [GitHub Wiki](https://github.com/InzLukaszFuszara/RLearningRuby/wiki)
- [GitHub Issues](https://github.com/InzLukaszFuszara/RLearningRuby/issues)

## Use both gems in a Ruby script

Install `neural_ruby` and `rlearning_ruby` for the same MRI Ruby. If you use Bundler, list both gems in your application Gemfile. NeuralRuby owns the tensors and Vulkan device.

```ruby
require 'neural_ruby'
require 'rlearning_ruby'

device = NeuralRuby::Device.vulkan
rewards = NeuralRuby.tensor([1, 2, 3], dtype: :f32, device: device)
returns = RLearningRuby.discounted_tensor_returns(rewards, gamma: 0.5)
p returns.to_a # [2.75, 3.5, 3.0]
```

The current tensor adapter reads one `f32` vector to CPU, computes the RL return and uploads the result through NeuralRuby to the original device.

## Use RLearningRuby with RoboticRuby

Import `robotic_ruby` and `rlearning_ruby` in the same MRI Ruby script. Drive the simulator through `RoboticRuby::World#step`, define rewards from the returned state in your script, then call `RLearningRuby.discounted_returns(rewards, gamma:)`. The example uses simulated height changes as rewards and prints `[2.75, 3.5, 3.0]`. [Example](examples/robotic_ruby_rewards.rb)

For the RoboticRuby version tested in CI, build its native extension with `bundle exec rake compile` in its source checkout, then add its `lib` directory to the Ruby load path. After compiling RLearningRuby, run from its checkout:

```sh
ruby -I /path/to/RoboticRuby/lib -I lib examples/robotic_ruby_rewards.rb
```

With a RoboticRuby gem installed in the same Ruby, `require 'robotic_ruby'` resolves through RubyGems. NeuralRuby can also be imported in the script when you need tensors.

## Diagnostic packages

`RLearningRuby-<version>-linux-x86_64.AppImage` and `RLearningRuby-<version>-windows-x86_64.exe` run `compatibility` (the default) or `benchmark`. Both require MRI Ruby 3.3+, both gems and a compatible Vulkan driver. The executable finds Ruby on `PATH`; set `RLEARNINGRUBY_RUBY` to select a specific Ruby. `compatibility` checks the combined Ruby API and Vulkan calculation. `benchmark` also reports timing samples in JSON. [Release criteria](ROADMAP.md#rlearningruby-diagnostic-packages) · [RLearningRuby Releases](https://github.com/InzLukaszFuszara/RLearningRuby/releases)

## Licenses

Source code and executable examples use [GPL-3.0-only](LICENSES/GPL-3.0-only.txt). Original documentation uses [CC BY-SA 4.0](LICENSES/CC-BY-SA-4.0.txt). Attribute its reuse to RLearningRuby Contributors and indicate changes. [REUSE.toml](REUSE.toml) records SPDX metadata.

## Po polsku

RLearningRuby to moduł uczenia ze wzmocnieniem dla NeuralRuby. Publiczne API obliczeniowe jest w Rust. Użytkownik pisze skrypty w Ruby i wywołuje obliczenia przez natywne rozszerzenie MRI. Wersja `0.0.1` oblicza na CPU zdyskontowane zwroty pełnego epizodu. Przykład wyżej zwraca `[2.75, 3.5, 3.0]`. Do uruchomienia potrzebujesz MRI Ruby 3.3+, Bundlera, stabilnego Rust, kompilatora C, Make i libclang.

- [Instrukcja użytkownika po polsku](wiki/Podrecznik-uzytkownika.md)
- [Plan wersji, matematyka i scenariusze BDD](ROADMAP.md#po-polsku)
- [Polski opis inwentarza TorchRL](docs/torchrl-inventory.md#po-polsku)
- [Informacje o wydaniu 0.0.1](docs/release-notes/0.0.1.md#po-polsku)
- [Integracja i plan pakietów RLearningRuby](ROADMAP.md#integracja-i-wydania-aplikacji-rlearningruby)

Ten sam skrypt może importować `robotic_ruby` i `rlearning_ruby` przez `require`. Przykład liczy zwroty RL z nagród wyznaczonych na podstawie stanu symulatora. AppImage i EXE służą do kontroli zgodności i pomiarów. Korzystają z MRI Ruby, obu gemów i sterownika Vulkan zainstalowanych na komputerze.

Kod jest na licencji GPL-3.0-only, a oryginalna dokumentacja na CC BY-SA 4.0. Reguły REUSE oraz teksty licencji są dostępne powyżej.
