# RLearningRuby Roadmap

English is the primary language for code, API names, diagnostics and documentation. Each release updates the Polish quick start, user manual and release notes. The public Rust API defines the numerical contract. MRI calls the same implementation through a native Rust extension and exposes idiomatic Ruby methods.

## Versions

| Version | Scope | Acceptance and tracking |
| --- | --- | --- |
| `0.0.1` | Cargo crate, Ruby extension, CPU reward-to-go, CI, Cucumber, benchmark, TorchRL inventory and manual | Rust and Ruby return the same fixture. CI reports formatting, Clippy, RuboCop, BDD and REUSE. [Release notes](docs/release-notes/0.0.1.md) · [Issue #9](https://github.com/InzLukaszFuszara/RLearningRuby/issues/9) |
| `0.0.2` | Typed `Transition`, `Episode`, discrete and continuous specs, environment interface and seeded CPU environment | A time-limit transition bootstraps and an actual terminal transition does not. [Issue #2](https://github.com/InzLukaszFuszara/RLearningRuby/issues/2) |
| `0.1.0` | Bounded ring replay with seeded uniform sampling and tabular Q-learning | Test wraparound, sample determinism and learning on a small MDP. [Issue #4](https://github.com/InzLukaszFuszara/RLearningRuby/issues/4) |
| `0.2.0` | Extend the NeuralRuby gem adapter to batches | Verify supported gem pairs, tensor/device behavior and transfer counts using the upstream API. [Issue #4](https://github.com/InzLukaszFuszara/RLearningRuby/issues/4) |
| `0.3.0` | DQN, target network updates and prioritized replay | Compare TD targets against TorchRL and observe learning over fixed seeds. [Issue #1](https://github.com/InzLukaszFuszara/RLearningRuby/issues/1) |
| `0.4.0` | Policy distributions, REINFORCE, A2C and clipped PPO with GAE | Match advantage and loss fixtures, test probability and entropy terms and run policy rollouts. [Issue #1](https://github.com/InzLukaszFuszara/RLearningRuby/issues/1) |
| `0.5.0` | Continuous-action SAC and TD3, offline dataset interface, CQL/IQL prototypes | Verify bounded actions, twin Q targets and offline/online splits. [Issue #5](https://github.com/InzLukaszFuszara/RLearningRuby/issues/5) |
| `0.6.0` | Vectorized environments, collectors, deterministic evaluation and versioned checkpointing | Resume a run with the same RNG and replay state. Report environment steps per second and end-to-end training metrics. [Issue #5](https://github.com/InzLukaszFuszara/RLearningRuby/issues/5) |
| `0.7.0` | RLearningRuby diagnostic AppImage and EXE previews and RoboticRuby diagnostic interoperability | Check both gems in the host Ruby and verify that RoboticRuby can invoke the RLearningRuby package on each platform. [Issue #3](https://github.com/InzLukaszFuszara/RLearningRuby/issues/3) |
| `0.8.0` | Distributed collection, multi-agent pilot and sim-to-real validation with MuJoCo through RoboticRuby and with HIL | Verify per-agent masks, bounded queues, calibration contracts and fault handling before hardware motion. [Issue #6](https://github.com/InzLukaszFuszara/RLearningRuby/issues/6) |
| `0.9.0` | Release candidate, API freeze, checkpoint migration and staged RoboticRuby hardware validation | Pass independent safety gates at each stage, run the release matrix, compare baselines and migrate a prior checkpoint. [Issue #6](https://github.com/InzLukaszFuszara/RLearningRuby/issues/6) |
| `1.0.0` | Stable Rust/Ruby APIs, compatibility table, versioned data formats, bilingual manual and stable diagnostic packages | Pass unit, BDD, packaging and benchmark gates. Publish documented assets and SHA-256 files. [Issue #3](https://github.com/InzLukaszFuszara/RLearningRuby/issues/3) |

TorchRL capabilities outside this sequence include planning with learned dynamics, LLM/VLA post-training, large-scale serving and advanced multi-agent losses. Each needs a versioned issue and a backend capability check before adoption.

## Integration contract

- RLearningRuby owns environments, trajectories, replay, rollout collection, RL-specific returns and targets, agent orchestration and evaluation. NeuralRuby owns tensors, tensor operators, devices, Vulkan execution, layers, autograd, and optimizers. RLearningRuby calls the released public NeuralRuby Rust/Ruby APIs for those operations. RL-specific scalar CPU fixtures stay in RLearningRuby for correctness checks.
- The user script runs in MRI and imports `neural_ruby` and `rlearning_ruby`. The current `RLearningRuby.discounted_tensor_returns(rewards, gamma:)` accepts a one-dimensional NeuralRuby `:f32` tensor, invokes the Rust return calculation on the host and uses the public Ruby API to return a tensor on the original device. These reads and uploads are explicit in the performance contract.
- A Ruby script can import RoboticRuby alongside RLearningRuby. Simulation state comes from `RoboticRuby::World#step`, and the script maps that state to rewards consumed by `RLearningRuby.discounted_returns`. NeuralRuby can supply tensors in the same process. A pinned RoboticRuby source build and the shared script cover this integration in CI. RoboticRuby owns the planned [MuJoCo](https://mujoco.org/) backend, including MJCF model loading, reset, stepping and state. RLearningRuby uses the RoboticRuby simulation API for training and evaluation and has no direct MuJoCo dependency.
- The RLearningRuby standalone diagnostics import `neural_ruby` and `rlearning_ruby` in one Ruby process. RoboticRuby owns orchestration when diagnostics span multiple applications. Pick the installed interpreter via `PATH` or `RLEARNINGRUBY_RUBY`. The compatibility entry point checks device and tensor metadata, reward-to-go and a Vulkan addition. The benchmark entry point also measures CPU reward-to-go and the adapter round trip separately.

- `0.0.1` uses `RLearningRuby.discounted_returns(rewards, gamma:)`. Planned Ruby interfaces include `Env#reset(seed:)`, `Env#step(action)`, `ReplayBuffer#sample(batch_size:, rng:)`, `Episode#each` (returns an enumerator without a block), `Transition#terminated?` and `Transition#truncated?`. Reserve `!` for operations whose in-place behavior has a corresponding value-returning alternative. Return fresh objects for pure operations and use normal Ruby exceptions.
- The Rust crate in `crates/rlearningruby` holds the public engine API. Ruby bindings in `ext/rlearning_ruby` convert at the boundary and call the Rust API. Environment and policy protocols will accept user-written Ruby objects by behavior. Document ownership, thread affinity and device synchronization before adding callbacks or worker threads.
- The pinned NeuralRuby `0.0.1` contract uses `NeuralRuby::Device.vulkan(index: 0)`, `NeuralRuby.tensor(values, dtype: :f32, device: gpu)` and `Tensor#to_a` in Ruby. In Rust, the corresponding operations are `Device::vulkan`, `Tensor::from_slice` and `Tensor::to_vec`. These perform actual transfers. Preserve `DeviceError` and `ShapeError` context on Ruby calls and chain caused errors in Rust. Keep replay state and seeded CPU baselines in host memory. Use the supported tensor shape and dtype on each NeuralRuby version. [NeuralRuby README](https://github.com/InzLukaszFuszara/NeuralRuby/blob/3006923b30755b0b5e706358c3629343f628bd76/README.md)
- Neural training requires released, tested NeuralRuby autograd and an optimizer. Its roadmap targets autograd at `0.2.0` and optimizers at `0.3.0`. Treat these numbers as upstream prerequisites and test actual availability before enabling an adapter. Use `NeuralRuby::RL` only through a future upstream integration contract. The initial namespace is `RLearningRuby` and both libraries can be loaded by the same Ruby script. [NeuralRuby Ruby API](https://github.com/InzLukaszFuszara/NeuralRuby/blob/3006923b30755b0b5e706358c3629343f628bd76/docs/ruby-api-inventory.md)

## Physical robotics and sim-to-real validation

The reference chain is **Orange Pi (RLearningRuby and RoboticRuby) ↔ UDP/IPv6 ↔ NUCLEO-H563ZI / FreeRTOS ↔ CAN/CAN-FD ↔ SteadyWin GIM6010-8 dual-encoder drives**. RoboticRuby provides the simulation and hardware interfaces, robot state, frame mappings and telemetry for this chain. RoboticRuby owns the DDS schemas and transport adapters it exposes to Ruby scripts. RLearningRuby consumes the observations and returns through the RoboticRuby API. Ruby scripts compose both gems in one process. RLearningRuby owns training, inference, evaluation and logging of policy decisions. The local controller and independent safety functions enforce the conditions for motion. Hardware capabilities and safety limits must be verified for the actual actuator, firmware, payload and installation.

### 0.8.0 — Simulation and hardware-in-the-loop

| Risk | Planned work and acceptance |
| --- | --- |
| Sim-to-real model and calibration errors | Use a versioned joint and frame map across URDF/MJCF, RoboticRuby and STM32 firmware. Check units, axis signs, homing and alignment between motor-side and output-side encoders. Identify mass, center of mass, inertia, friction, compliance and backlash. Include encoder quantization, noise, drift and offset plus actuator current, torque, speed and thermal saturation. Evaluate domain randomization with fixed seeds and held-out parameter combinations. |
| Delay, jitter and packet loss | Log observation age, command age and actual step duration. Inject latency, jitter, loss, reordering and duplication across UDP/IPv6, FreeRTOS queues and CAN/CAN-FD. Specify sequence numbers, a session identity and freshness checks. Use receiver-local monotonic timing for timeouts and document any clock synchronization used for end-to-end age. Verify bounded queues and an independent local watchdog. Assess observation and action history or recurrent policies only against measured delay distributions. |
| Unsafe actions, gripping and perception | Evaluate action-rate penalties, bounded action smoothing, force limits, and collision/drop penalties. Inject encoder disagreement, out-of-range commands, stale frames and ambiguous detections. In the A-to-B manipulation fixture, only a confirmed red ball in zone A may request the task. Test a blue ball, an empty zone, occlusion and changing lighting. Verify that controller constraints remain effective under high policy reward. |

The gate for `0.8.0` requires a reproducible MuJoCo rollout through RoboticRuby with a fixed model, seed and action trace, followed by hardware-in-the-loop (HIL) fault tests with hazardous motion inhibited. Record randomization ranges, sensor tolerances, transport-delay distributions, rejected commands and the resulting safe-state transitions. Keep the existing distributed collector and multi-agent mask tests.

### 0.9.0 — Staged validation on hardware

Use the MuJoCo runs from `0.8.0` as the simulation baseline for comparison against hardware telemetry collected by RoboticRuby.

1. Confirm the frame and calibration contract, firmware and watchdog behavior, guarded workspace and independent physical E-stop before enabling a test stage. Use approved limits for position, velocity, action rate, current, torque, and gripper force. Define the protective response to avoid uncontrolled descent or dropped loads on gravity-loaded axes. Keep actuation inhibited after a fault or E-stop until a deliberate re-arm.
2. Progress from passive signal and encoder checks to a guarded single-axis test, then reduced-energy unloaded multi-axis motion and finally guarded manipulation. Begin with observation-only policy evaluation. Advance only after a recorded review of the prior stage. On packet timeout, CAN fault, encoder disagreement, poor perception confidence or a limit violation, use the defined protective response. Validate any conventional fallback controller separately, with explicit conditions for entering it.
3. Log policy and firmware versions, calibration, payload, device state, action and observation timestamps, limits and stop reasons through RoboticRuby. Include network tail latency, jitter, rejected commands, tracking error, grip/drop incidents and stopping performance in release evidence. Re-run checks after configuration changes, mechanical wear, perception drift or lighting changes. Keep the API freeze, checkpoint migration and release benchmark gates.

For industrial applications, review the applicable robot integration and cell safety requirements as part of the system risk assessment. [ISO 10218-2:2025](https://www.iso.org/standard/73934.html)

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
| Diagnostic releases | Linux and Windows downloads, SHA-256, licenses, supported drivers, compatibility checks and benchmark reports |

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

  Scenario Outline: Check compatibility and benchmark the two gems
    Given a verified RLearningRuby diagnostic package on <platform>
    And MRI Ruby has both gems installed with a working Vulkan device
    When the package runs compatibility and benchmark
    Then the compatibility report confirms the Ruby and Vulkan results
    And the benchmark report includes CPU and tensor round-trip timing samples

    Examples:
      | platform     |
      | Linux x86_64 |
      | Windows x64  |
```

[RoboticRuby integration BDD](features/robotic_ruby.feature) runs the shared Ruby script against both native extensions.

### RoboticRuby hardware safety acceptance scenarios

```gherkin
Feature: RoboticRuby sim-to-real release gates

  Scenario: Repeat a MuJoCo rollout through the RoboticRuby API
    Given a versioned MJCF model and a fixed seed in RoboticRuby
    When RLearningRuby runs the same action trace twice through RoboticRuby
    Then the observations and returns agree within the documented tolerances

  Scenario: Reject stale commands after a communication gap
    Given a hardware-in-the-loop test with hazardous motion inhibited
    When UDP packets stop arriving or the CAN link faults
    Then the local controller enters the configured protective state
    And delayed commands from the previous session cannot restart motion

  Scenario: Withhold motion when perception cannot confirm the target
    Given the task requires a confirmed red ball in zone A
    When only a blue ball is visible or the observation is stale or ambiguous
    Then the task remains idle

  Scenario: Require explicit re-arm after an emergency stop
    Given the guarded hardware test triggered its independent emergency stop
    When communication returns and the policy sends a valid command
    Then motion stays inhibited until the deliberate re-arm procedure succeeds
```

## GitHub Actions, issues and benchmarks

Pull requests and main pushes run Rust and Ruby unit tests, Cucumber, RuboCop, `cargo fmt`, Clippy and REUSE. CI uploads benchmark JSON Lines and runner metadata. Benchmark pull requests use a smoke workload. The main branch and manually triggered runs use the full workload. Compare timings on the same runner class only and keep the raw samples. Track each new capability in a GitHub issue with a version, API, math or behavior, BDD acceptance and a benchmark metric when applicable. [Benchmark baseline](docs/benchmarks.md) · [GitHub Issues](https://github.com/InzLukaszFuszara/RLearningRuby/issues)

## RLearningRuby diagnostic packages

GitHub Actions builds `RLearningRuby-<version>-linux-x86_64.AppImage` and `RLearningRuby-<version>-windows-x86_64.exe`. The packages run diagnostics with the installed MRI, `neural_ruby`, `rlearning_ruby` and Vulkan driver. The Linux job tests both commands on Lavapipe. Windows CI validates the diagnostic executable, with Vulkan validation on a Windows machine with a supported driver as a release criterion. Tag-matched publication includes SHA-256 sums and JSON diagnostics on [RLearningRuby Releases](https://github.com/InzLukaszFuszara/RLearningRuby/releases). Maintain the platform and gem matrix, license notices, and EN/PL release notes through the planned `0.7.0` preview and `1.0.0` stable release.

### Cross-package diagnostics with RoboticRuby

RoboticRuby's diagnostic AppImage or EXE uses `NEURALRUBY_EXECUTABLE` for the NeuralRuby package and `RLEARNINGRUBY_EXECUTABLE` for the RLearningRuby package on the same platform. The RLearningRuby package provides the `compatibility` and `benchmark` commands, JSON on standard output on success and a nonzero exit status on failure. The three-gem user script imports `robotic_ruby`, `neural_ruby` and `rlearning_ruby` into one MRI Ruby process. The two executable paths are settings for the RoboticRuby diagnostic runner.

The preview acceptance check covers paths with spaces, propagation of child failures and separate reporting of simulation and gem timings. It checks executable interoperability once the RoboticRuby and NeuralRuby diagnostic packages are available for the test platform. [RoboticRuby roadmap](https://github.com/InzLukaszFuszara/RoboticRuby/blob/main/ROADMAP.md)

```gherkin
Feature: RoboticRuby invokes the RLearningRuby diagnostic package

  Scenario: Collect compatibility and benchmark reports from RLearningRuby
    Given the RoboticRuby diagnostic runner has the platform paths for NeuralRuby and RLearningRuby
    When RoboticRuby invokes compatibility and benchmark on the RLearningRuby package
    Then RoboticRuby receives valid JSON reports and records the child exit status
```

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
| `0.7.0` | Testowe pakiety AppImage i EXE, macierz zgodności gemów oraz test uruchamiania diagnostyki RLearningRuby z RoboticRuby. |
| `0.8.0` | Zbieranie rozproszone, środowiska wieloagentowe i walidacja sim-to-real w MuJoCo przez RoboticRuby oraz w HIL. |
| `0.9.0` | Kandydat do wydania, zamrożenie API, migracje checkpointów, benchmarki i etapowe testy sprzętowe przez RoboticRuby. |
| `1.0.0` | Stabilne API Rust i Ruby, format danych, dwujęzyczny podręcznik i pakiety diagnostyczne. |

**Matematyka.** Wzory w sekcji [Mathematics](#mathematics) obejmują rekurencję zwrotu $G_t$, błąd TD, uczenie Q, DQN, GAE, PPO, SAC i IQL. Stan terminalny zeruje wartość przyszłą. Limit czasu pozwala użyć wartości ostatniej obserwacji, a zarazem kończy sumowanie GAE w tym epizodzie. Dla nagród `[1, 2, 3]` i dyskonta `0.5` zwroty to `[2.75, 3.5, 3.0]`.

**Szkic podręcznika.** Instalacja i pierwszy skrypt, środowiska i algorytmy, adapter NeuralRuby i Vulkan, ewaluacja i checkpointy oraz wydania aplikacji. Publiczny kontrakt obliczeń pozostaje w Rust. Skrypty użytkownika używają słów kluczowych, predykatów z `?` i standardowych wyjątków Ruby.

**BDD.** Dwa scenariusze `0.0.1` sprawdzają zwroty i błąd dyskonta. Dalsze scenariusze obejmują maski zakończenia i limitu czasu, odczyt danych po transferze Vulkan oraz diagnostykę obu gemów z AppImage i EXE. Zgłoszenie na GitHubie określa docelową wersję, kontrakt API, matematykę, kryterium BDD i właściwy pomiar.

### Bezpieczeństwo fizyczne i sim-to-real w 0.8.0–0.9.0

Tor integracji to **Orange Pi (RLearningRuby i RoboticRuby) ↔ UDP/IPv6 ↔ NUCLEO-H563ZI / FreeRTOS ↔ CAN/CAN-FD ↔ napędy SteadyWin GIM6010-8 z dwoma enkoderami**. RoboticRuby odpowiada za integrację z [MuJoCo](https://mujoco.org/), wczytywanie modeli MJCF, reset i krok symulacji oraz za interfejsy sprzętowe, mapę układów odniesienia i telemetrię. RLearningRuby korzysta z symulacji przez API RoboticRuby, bez bezpośredniej zależności od MuJoCo. RLearningRuby odpowiada za trening, wnioskowanie i ocenę polityki. Dopuszczenie ruchu oraz reakcję ochronną egzekwują sterownik lokalny i niezależne funkcje bezpieczeństwa.

- **`0.8.0` — MuJoCo przez RoboticRuby i HIL.** Potwierdzić powtarzalność przebiegu dla tego samego modelu, ziarna i sekwencji akcji. Ujednolić jednostki, znaki osi, układy odniesienia i punkty zerowe w URDF/MJCF, RoboticRuby i firmware STM32. Zweryfikować oba enkodery, tarcie, luzy, podatność, masę i bezwładność oraz ograniczenia napędów. W symulacji losować parametry w określonych zakresach, a testy prowadzić również na wcześniej niewidzianych kombinacjach. W HIL z zablokowanym niebezpiecznym ruchem wstrzykiwać opóźnienia, jitter, utratę, duplikację i zmianę kolejności pakietów oraz awarie CAN. Sprawdzić świeżość komend, numery sekwencji, kolejki i niezależny lokalny watchdog. Testować ograniczenia akcji i siły chwytu oraz reakcję na pustą strefę, niebieską piłkę, zasłonięcie celu i zmianę oświetlenia.
- **`0.9.0` — etapowa walidacja sprzętowa.** Porównać przebiegi referencyjne z MuJoCo z telemetrią sprzętu zebraną przez RoboticRuby. Zacząć od obserwacji i sprawdzenia sygnałów. Kolejne etapy to osłonięta próba pojedynczej osi, ruch wielu osi bez obciążenia przy ograniczonej energii i dopiero potem manipulacja w zabezpieczonym stanowisku. W każdym etapie zweryfikować niezależny fizyczny E-Stop, twarde limity oraz lokalną reakcję na utratę komunikacji, rozbieżność enkoderów lub przekroczenie limitu. Dla osi obciążonych grawitacyjnie sprawdzić, czy reakcja zapobiega niekontrolowanemu opadaniu. Wznowienie ruchu wymaga świadomego ponownego uzbrojenia. Tryb rezerwowy przechodzi odrębną walidację. Rejestrować przez RoboticRuby opóźnienia, jitter, odrzucone komendy, błędy śledzenia, zatrzymania i upuszczenia przedmiotów. Powtarzać kwalifikację po zmianie konfiguracji, zużyciu mechaniki lub pogorszeniu percepcji.

### Integracja i wydania aplikacji RLearningRuby

Skrypt Ruby importuje `neural_ruby` i `rlearning_ruby`. RLearningRuby odpowiada za RL. Tensory, urządzenia, Vulkan, warstwy, autograd i optymalizatory pochodzą z publicznego API NeuralRuby. Adapter `discounted_tensor_returns` odczytuje wektor `:f32`, liczy zwroty na CPU i tworzy tensor wyniku na tym samym urządzeniu przez NeuralRuby.

Skrypt może importować `robotic_ruby`, `neural_ruby` i `rlearning_ruby` w jednym procesie MRI. RoboticRuby utrzymuje schematy DDS i udostępnia skryptom interfejs do obserwacji i telemetrii. Stan z `RoboticRuby::World#step` służy do wyznaczania nagród dla `RLearningRuby.discounted_returns`. GitHub Actions sprawdza taki skrypt z oboma rozszerzeniami natywnymi.

Pakiety `RLearningRuby-<wersja>-linux-x86_64.AppImage` i `RLearningRuby-<wersja>-windows-x86_64.exe` uruchamiają `compatibility` oraz `benchmark` i zapisują wynik w JSON na standardowe wyjście. Korzystają z zainstalowanego MRI Ruby, obu gemów i Vulkan. Interpreter można wskazać przez `RLEARNINGRUBY_RUBY`. Testowe wydania pozostają w planie `0.7.0`, a stabilne w `1.0.0`. Zgodny tag uruchamia publikację pakietów, sum SHA-256 i raportów na GitHub Releases.

Pakiet diagnostyczny RoboticRuby uruchamia pakiet NeuralRuby wskazany przez `NEURALRUBY_EXECUTABLE` oraz pakiet RLearningRuby wskazany przez `RLEARNINGRUBY_EXECUTABLE`. RLearningRuby dostarcza polecenia `compatibility` i `benchmark`, raporty JSON i kody wyjścia. Test pakietów obejmuje ścieżki ze spacjami, przekazywanie błędów procesów potomnych oraz oddzielne raportowanie pomiarów symulacji i gemów. Do testu potrzebne są pakiety diagnostyczne wszystkich trzech projektów dostępne na danej platformie.
