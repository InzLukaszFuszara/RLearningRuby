# RLearningRuby user manual

## Install from source

Install MRI Ruby 3.3 or later with headers, Bundler, stable Rust, a C compiler, Make and libclang. Clone [RLearningRuby](https://github.com/InzLukaszFuszara/RLearningRuby) and run these commands from its root.

```sh
bundle install
bundle exec rake compile
bundle exec ruby -Ilib examples/discounted_returns.rb
```

## Write a script

Save this example as `experiment.rb` and run `bundle exec ruby -Ilib experiment.rb`.

```ruby
require 'rlearning_ruby'

rewards = [1, 2, 3]
p RLearningRuby.discounted_returns(rewards, gamma: 0.5)
```

The output is `[2.75, 3.5, 3.0]`. Give the rewards in order from the first transition to the final one. At discount `0`, each return is its immediate reward. At `1`, it is the undiscounted sum of the remaining rewards, including the current one. An empty episode returns `[]`. This version processes one complete episode at a time.

## Diagnose execution

| Symptom | Action |
| --- | --- |
| Ruby cannot load the extension | Run `bundle exec rake compile` and rerun the script using the same MRI. |
| The build cannot find libclang | Install libclang where the linker can find it or set `LIBCLANG_PATH` to its directory. |
| `ArgumentError` | Check that every reward is finite and `gamma:` is between `0` and `1` inclusive. |
| `RangeError` | Reduce the magnitude of the rewards to keep sums inside the `f64` range. |

The CPU calculation runs without Vulkan. Planned NeuralRuby integration adds a tensor adapter, native training and desktop packages. [Roadmap](https://github.com/InzLukaszFuszara/RLearningRuby/blob/main/ROADMAP.md)

Documentation is CC BY-SA 4.0, attributed to RLearningRuby Contributors. [License](https://github.com/InzLukaszFuszara/RLearningRuby/blob/main/LICENSES/CC-BY-SA-4.0.txt)
