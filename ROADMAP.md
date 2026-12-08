# RLearningRuby Roadmap

English is the primary language for code, API names, diagnostics and documentation. Each release updates the Polish quick start, user manual and release notes. The public Rust API defines the numerical contract. MRI calls the same implementation through a native Rust extension and exposes idiomatic Ruby methods.

## Versions

| Version | Scope | Acceptance and tracking |
| --- | --- | --- |
| `0.0.1` | Cargo crate, Ruby extension, CPU reward-to-go, CI, Cucumber, benchmark, TorchRL inventory and manual | Rust and Ruby return the same fixture. CI reports formatting, Clippy, RuboCop, BDD and REUSE. |
| `0.0.2` | Typed `Transition`, `Episode`, discrete and continuous specs, environment interface and seeded CPU environment | A time-limit transition bootstraps and an actual terminal transition does not. [Issue #2](https://github.com/InzLukaszFuszara/RLearningRuby/issues/2) |
| `0.1.0` | Bounded ring replay with seeded uniform sampling and tabular Q-learning | Test wraparound, sample determinism and learning on a small MDP. [Issue #4](https://github.com/InzLukaszFuszara/RLearningRuby/issues/4) |
| `0.2.0` | NeuralRuby API adapter and external application compatibility | Verify supported NeuralRuby versions, the application entry point and tensor/device behavior using the upstream API. [Issue #4](https://github.com/InzLukaszFuszara/RLearningRuby/issues/4) |
| `0.3.0` | DQN, target network updates and prioritized replay | Compare TD targets against TorchRL and observe learning over fixed seeds. [Issue #1](https://github.com/InzLukaszFuszara/RLearningRuby/issues/1) |
| `0.4.0` | Policy distributions, REINFORCE, A2C and clipped PPO with GAE | Match advantage and loss fixtures, test probability and entropy terms and run policy rollouts. [Issue #1](https://github.com/InzLukaszFuszara/RLearningRuby/issues/1) |
| `0.5.0` | Continuous-action SAC and TD3, offline dataset interface, CQL/IQL prototypes | Verify bounded actions, twin Q targets and offline/online splits. [Issue #5](https://github.com/InzLukaszFuszara/RLearningRuby/issues/5) |
| `0.6.0` | Vectorized environments, collectors, deterministic evaluation and versioned checkpointing | Resume a run with the same RNG and replay state. Report environment steps per second and end-to-end training metrics. [Issue #5](https://github.com/InzLukaszFuszara/RLearningRuby/issues/5) |
| `0.7.0` | RLearningRuby AppImage and EXE previews | Launch the same RL Ruby script on clean Linux and Windows systems using a separate NeuralRuby installation. [Issue #3](https://github.com/InzLukaszFuszara/RLearningRuby/issues/3) |
| `0.8.0` | Distributed collection prototype and multi-agent pilot | Bound queues, timeouts and stale-policy behavior. Verify per-agent episode masks. [Issue #6](https://github.com/InzLukaszFuszara/RLearningRuby/issues/6) |
| `0.9.0` | Release candidate, API freeze, checkpoint migration, performance and documentation review | Run the release matrix, compare repeatable baselines and migrate a prior checkpoint. [Issue #6](https://github.com/InzLukaszFuszara/RLearningRuby/issues/6) |
| `1.0.0` | Stable Rust/Ruby APIs, compatibility table, versioned data formats, bilingual manual and stable application packages | Pass unit, BDD, packaging and benchmark gates. Publish documented assets and SHA-256 files. [Issue #3](https://github.com/InzLukaszFuszara/RLearningRuby/issues/3) |

TorchRL capabilities outside this sequence include planning with learned dynamics, LLM/VLA post-training, large-scale serving and advanced multi-agent losses. Each needs a versioned issue and a backend capability check before adoption.

## Integration contract

- RLearningRuby owns environments, trajectories, replay, rollout collection, RL-specific returns and targets, agent orchestration and evaluation. NeuralRuby owns tensors, tensor operators, devices, Vulkan execution, layers, autograd, and optimizers. RLearningRuby calls the released public NeuralRuby Rust/Ruby APIs for those operations. RL-specific scalar CPU fixtures stay in RLearningRuby for correctness checks.
- Set `NEURALRUBY_EXECUTABLE` to the separately installed NeuralRuby AppImage on Linux or NeuralRuby EXE on Windows. The Rust launcher resolves the configured path. `rlearningruby neuralruby-path` checks the path and `rlearningruby neuralruby -- [ARG ...]` forwards arguments supported by that installation as separate process arguments. The launcher reports missing or unusable paths and child failures. Pure RL primitives remain usable independently.
- For packaged neural workloads, the external application must expose a documented script entry point or API transport. After that interface ships, test the actual versions and capabilities before starting a workload. A checked path and successful process launch establish executable availability. A separate compatibility test must exercise the public API through the supported entry point.

- `0.0.1` uses `RLearningRuby.discounted_returns(rewards, gamma:)`. Planned Ruby interfaces include `Env#reset(seed:)`, `Env#step(action)`, `ReplayBuffer#sample(batch_size:, rng:)`, `Episode#each` (returns an enumerator without a block), `Transition#terminated?` and `Transition#truncated?`. Reserve `!` for operations whose in-place behavior has a corresponding value-returning alternative. Return fresh objects for pure operations and use normal Ruby exceptions.
- The Rust crate in `crates/rlearningruby` holds the public engine API. Ruby bindings in `ext/rlearning_ruby` convert at the boundary and call the Rust API. Environment and policy protocols will accept user-written Ruby objects by behavior. Document ownership, thread affinity and device synchronization before adding callbacks or worker threads.
- The pinned NeuralRuby `0.0.1` contract uses `NeuralRuby::Device.vulkan(index: 0)`, `NeuralRuby.tensor(values, dtype: :f32, device: gpu)` and `Tensor#to_a` in Ruby. In Rust, the corresponding operations are `Device::vulkan`, `Tensor::from_slice` and `Tensor::to_vec`. These perform actual transfers. Preserve `DeviceError` and `ShapeError` context on Ruby calls and chain caused errors in Rust. Keep replay state and seeded CPU baselines in host memory. Use the supported tensor shape and dtype on each NeuralRuby version. [NeuralRuby README](https://github.com/InzLukaszFuszara/NeuralRuby/blob/3006923b30755b0b5e706358c3629343f628bd76/README.md)
- Neural training requires released, tested NeuralRuby autograd and an optimizer. Its roadmap targets autograd at `0.2.0` and optimizers at `0.3.0`. Treat these numbers as upstream prerequisites and test actual availability before enabling an adapter. Use `NeuralRuby::RL` only through a future upstream integration contract. The initial namespace is `RLearningRuby` and both libraries can be loaded by the same Ruby script. [NeuralRuby Ruby API](https://github.com/InzLukaszFuszara/NeuralRuby/blob/3006923b30755b0b5e706358c3629343f628bd76/docs/ruby-api-inventory.md)

## Mathematics

Use transition $(s_t,a_t,r_t,s_{t+1},d_t,c_t)$, where $r_t$ is observed after action $a_t$, $d_t$ marks termination and $c_t$ marks truncation. Define the bootstrap mask $m_t=1-d_t$ and the trajectory continuation mask $b_t=1-(d_t\lor c_t)$. A truncated transition uses its final pre-reset observation. With $\gamma\in[0,1]$:

| Version | Computation |
| --- | --- |
| `0.0.1` | Complete-episode reward-to-go $G_T=0$, $G_t=r_t+\gamma G_{t+1}$. One backward pass takes $O(T)$ time and $O(T)$ output space. Rust uses finite `f64`, accepts empty input and rejects overflow. |
| `0.0.2`–`0.1.0` | TD error $\delta_t=r_t+\gamma m_t V(s_{t+1})-V(s_t)$. Tabular Q-learning updates $Q(s_t,a_t)\leftarrow Q(s_t,a_t)+\alpha[r_t+\gamma m_t\max_a Q(s_{t+1},a)-Q(s_t,a_t)]$. |
| `0.3.0` | DQN target $y_t=r_t+\gamma m_t\max_a Q_{\bar\theta}(s_{t+1},a)$ with detached targets and Huber loss $\ell_\kappa(Q_\theta-y_t)$. Priorities $p_i\propto(|\delta_i|+\varepsilon)^\alpha$ give importance weights proportional to $(Np_i)^{-\beta}$. |
| `0.4.0` | GAE recurses $A_t=\delta_t+\gamma\lambda b_t A_{t+1}$ with zero continuation at a batch boundary. For PPO let $\rho_t=\exp(\log\pi_\theta(a_t\mid s_t)-\log\pi_{old}(a_t\mid s_t))$. Maximize $\mathbb E[\min(\rho_t A_t,\operatorname{clip}(\rho_t,1-\epsilon,1+\epsilon)A_t)]$. Specify value loss and entropy coefficients independently. |
| `0.5.0` | SAC target $y_t=r_t+\gamma m_t(\min_j Q_{\bar\theta_j}(s_{t+1},a')-\alpha\log\pi(a'\mid s_{t+1}))$ for $a'\sim\pi$. TD3 uses the minimum of twin target critics and target actions with clipped noise. IQL estimates $V$ by minimizing the expectile loss $\lvert\tau-\mathbf1_{u<0}\rvert u^2$ for $u=Q-V$. |

The baseline fixture uses rewards `[1, 2, 3]` and $\gamma=0.5$, giving `[2.75, 3.5, 3.0]`. For terminal and truncated transitions with reward `2`, next value `10` and $\gamma=0.5$, the TD targets are respectively `2` and `7`. Future integration tests check explicit shapes, seed, dtype, device and tolerances against the pinned TorchRL reference.

## Documentation outline

| Chapter | Contents |
| --- | --- |
| Installation and first script | MRI prerequisites, build steps, Rust API, reward example, errors and diagnosis |
| Environments and algorithms | Specs, episode lifecycle, seeds, training loops and tabular, DQN, PPO and continuous-action examples |
| NeuralRuby backend | Supported release pairs, tensor shapes and devices, ownership, explicit transfers, Vulkan and clean setup |
| Evaluation and persistence | Reference fixtures, benchmarks, deterministic evaluation, checkpoints and migrations |
| Application releases | Linux and Windows downloads, SHA-256, licenses, supported drivers, troubleshooting and script smoke tests |

## BDD skeleton

The first two scenarios are executable in [features/discounted_returns.feature](features/discounted_returns.feature). Later scenarios are acceptance criteria for their target releases.

```gherkin
Feature: Discounted returns from a Ruby script

  Scenario: Compute reward-to-go for a complete episode
    Given episode rewards of 1, 2, and 3
    When the script computes returns with discount 0.5
    Then the returns are 2.75, 3.5, and 3.0

  Scenario: Reject an invalid discount
    Given episode rewards of 1, 2, and 3
    When the script computes returns with discount 1.1
    Then the script receives an ArgumentError
```

```gherkin
Feature: Episode boundaries

  Scenario Outline: Bootstrap only when the environment has not terminated
    Given a transition with reward 2 and next value 10
    And the transition was <end_reason>
    When I compute its TD target with discount 0.5
    Then the target equals <target>

    Examples:
      | end_reason | target |
      | terminal   | 2      |
      | truncated  | 7      |
```

```gherkin
Feature: NeuralRuby tensor backend

  Scenario: Upload a CPU batch explicitly
    Given a CPU batch of three scalar observations and a compatible Vulkan device
    When the Ruby script uploads the batch and reads it back
    Then the values match the input in the documented tolerance
    And the NeuralRuby transfer statistics report activity
```

```gherkin
Feature: Release packages

  Scenario Outline: Run the same Ruby script on each release platform
    Given a clean <platform> and the verified RLearningRuby release asset
    And NEURALRUBY_EXECUTABLE points to a compatible separately installed NeuralRuby application
    When RLearningRuby runs a Ruby RL script using NeuralRuby tensors
    Then the script completes and the tensor operations use the NeuralRuby API

    Examples:
      | platform     |
      | Linux x86_64 |
      | Windows x64  |
```

## GitHub Actions, issues and benchmarks

Pull requests and main pushes run Rust and Ruby unit tests, Cucumber, RuboCop, `cargo fmt`, Clippy and REUSE. CI uploads benchmark JSON Lines and runner metadata. Benchmark pull requests use a smoke workload. The main branch and manually triggered runs use the full workload. Compare timings on the same runner class only and keep the raw samples. Track each new capability in a GitHub issue with a version, API, math or behavior, BDD acceptance and a benchmark metric when applicable. [Benchmark baseline](docs/benchmarks.md) · [GitHub Issues](https://github.com/InzLukaszFuszara/RLearningRuby/issues)

## RLearningRuby application releases

Publish RLearningRuby assets as `RLearningRuby-<version>-linux-x86_64.AppImage` and `RLearningRuby-<version>-windows-x86_64.exe` on [RLearningRuby Releases](https://github.com/InzLukaszFuszara/RLearningRuby/releases). Target previews at `0.7.0` and stable packages at `1.0.0`. Package the RLearningRuby launcher, Ruby scripting runtime and RL extension. Users install NeuralRuby separately and set `NEURALRUBY_EXECUTABLE`. Build in a Linux/Windows GitHub Actions matrix and test the packaged RL example and a workload through the installed NeuralRuby API on each platform. Publish SHA-256 sums, third-party notices, bilingual notes and benchmark reports. Test Vulkan loader and driver compatibility on supported physical hardware. [NeuralRuby Releases](https://github.com/InzLukaszFuszara/NeuralRuby/releases)

## Po polsku

| Wersja | Zakres i kryterium odbioru |
| --- | --- |
| `0.0.1` | Rdzeń Rust, natywne rozszerzenie Ruby, zdyskontowane zwroty CPU, Cucumber, CI i benchmark. Przykład ma ten sam wynik w obu API. |
| `0.0.2` | Typy przejść i epizodów, przestrzenie akcji i środowisko z ziarnem. Stan terminalny i limit czasu mają odrębne testy. |
| `0.1.0` | Bufor pierścieniowy i tablicowe Q-learning. Test przepełnienia pojemności, odtwarzalne próbkowanie i uczenie w prostym MDP. |
| `0.2.0` | Adapter tensora i urządzenia NeuralRuby. Jawne transfery Vulkan, zgodność z wynikami CPU i czytelne błędy. |
| `0.3.0` | DQN i priorytety próbkowania. Sprawdzenie celów TD i uczenia na ustalonych ziarnach. |
| `0.4.0` | REINFORCE, A2C, PPO i GAE. Zgodność obliczeń przewagi i funkcji celu z danymi referencyjnymi. |
| `0.5.0` | SAC, TD3, dane offline i prototypy CQL/IQL. Test granic akcji, celów krytyków i podziału danych. |
| `0.6.0` | Środowiska wektorowe, kolektory, ewaluacja i wznawianie treningu. Stan RNG i bufora odtwarzają przebieg. |
| `0.7.0` | Testowe wydania RLearningRuby AppImage i EXE oraz macierz zgodności. |
| `0.8.0` | Prototyp zbierania rozproszonego i środowisk wieloagentowych. |
| `0.9.0` | Kandydat do wydania, zamrożenie API, migracje checkpointów i przegląd benchmarków. |
| `1.0.0` | Stabilne API Rust i Ruby, format danych, dwujęzyczny podręcznik i pakiety aplikacji. |

**Matematyka.** Wzory w sekcji [Mathematics](#mathematics) obejmują rekurencję zwrotu $G_t$, błąd TD, uczenie Q, DQN, GAE, PPO, SAC i IQL. Stan terminalny zeruje wartość przyszłą. Limit czasu pozwala użyć wartości ostatniej obserwacji, a zarazem kończy sumowanie GAE w tym epizodzie. Dla nagród `[1, 2, 3]` i dyskonta `0.5` zwroty to `[2.75, 3.5, 3.0]`.

**Szkic podręcznika.** Instalacja i pierwszy skrypt, środowiska i algorytmy, adapter NeuralRuby i Vulkan, ewaluacja i checkpointy oraz wydania aplikacji. Publiczny kontrakt obliczeń pozostaje w Rust. Skrypty użytkownika używają słów kluczowych, predykatów z `?` i standardowych wyjątków Ruby.

**BDD.** Dwa scenariusze `0.0.1` sprawdzają zwroty i błąd dyskonta. Dalsze scenariusze obejmują maski zakończenia i limitu czasu, odczyt danych po transferze Vulkan oraz uruchomienie skryptu z pakietu aplikacji. Zgłoszenie na GitHubie określa docelową wersję, kontrakt API, matematykę, kryterium BDD i właściwy pomiar.

### Integracja i wydania aplikacji RLearningRuby

RLearningRuby odpowiada za środowiska, epizody, replay, algorytmy i ewaluację RL. Tensory, urządzenia, Vulkan, warstwy, autograd i optymalizatory pochodzą z publicznego API NeuralRuby. Zmienna `NEURALRUBY_EXECUTABLE` wskazuje osobno zainstalowany AppImage lub EXE NeuralRuby. Polecenie `rlearningruby neuralruby-path` sprawdza ścieżkę, a `rlearningruby neuralruby -- [ARG ...]` przekazuje argumenty obsługiwane przez daną wersję. Integracja z aplikacją wymaga opublikowanego interfejsu uruchamiania skryptów lub komunikacji z API.

Pakiety `RLearningRuby-<wersja>-linux-x86_64.AppImage` i `RLearningRuby-<wersja>-windows-x86_64.exe` będą publikowane w RLearningRuby Releases. Plan obejmuje wersje testowe w `0.7.0` i stabilne w `1.0.0`. Każde wydanie ma zawierać sumy SHA-256, informacje licencyjne, instrukcje EN/PL i raport benchmarków. Test na czystym systemie sprawdza skrypt RL korzystający z osobno zainstalowanego NeuralRuby.
