# TorchRL source inventory

Source snapshot [pytorch/rl at 0645ec16](https://github.com/pytorch/rl/tree/0645ec16fa5d36c79b69d1b5e54979a40dd6dce4). [TSV index](torchrl-public-api.tsv) records 2,865 entries with module, identifier, kind, source path and 1-based line. It enumerates non-underscore, top-level Python function and class declarations in public package paths plus explicit non-private package re-exports from TorchRL imports. It retains multiple paths for aliases and re-exports. Class methods, private implementation modules, wildcard/dynamic exports and C++ bindings are outside the extraction rules. The names and paths are reference metadata. RLearningRuby implements its own APIs.

| Capability | Selected TorchRL symbols | Initial RLearningRuby target |
| --- | --- | --- |
| Environments and specs | `EnvBase`, `SerialEnv`, `ParallelEnv`, `Composite`, `Categorical`, `Bounded` and `check_env_specs` | Typed `Env` and specs in `0.0.2`, vector environments in `0.6.0` |
| Transforms | `Transform`, `Compose`, `TransformedEnv`, `ObservationNorm`, `RewardScaling`, `StepCounter` | Explicit transform pipeline, tested shape and episode masks |
| Experience collection | `Collector`, `AsyncCollector`, `MultiSyncCollector` and distributed collectors | Enumerable Ruby rollouts, Rust batching in `0.6.0` and distributed pilot in `0.8.0` |
| Replay and datasets | `ReplayBuffer`, `PrioritizedReplayBuffer`, `TensorDictReplayBuffer`, `LazyMemmapStorage`, `D4RLExperienceReplay`, `MinariExperienceReplay` | Replay in `0.1.0`, priority sampling in `0.3.0` and offline adapters in `0.5.0` |
| Actors, distributions and exploration | `QValueActor`, `ProbabilisticActor`, `TanhNormal`, `MaskedCategorical` and `EGreedyModule` | Discrete and continuous policies and Ruby policy objects |
| Returns and advantage estimation | `reward2go`, `td0_return_estimate`, `td1_return_estimate`, `td_lambda_return_estimate`, `generalized_advantage_estimate` and `vtrace_advantage_estimate` | `discounted_returns` in `0.0.1`, TD and GAE fixtures in later releases |
| Value and policy losses | `DQNLoss`, `DistributionalDQNLoss`, `A2CLoss`, `ClipPPOLoss`, `ReinforceLoss` and `HardUpdate` | DQN and target updates in `0.3.0`, policy losses in `0.4.0` |
| Continuous control and offline RL | `SACLoss`, `DiscreteSACLoss`, `TD3Loss`, `CQLLoss`, `IQLLoss` and `SoftUpdate` | SAC, TD3 and offline pilots in `0.5.0` |
| Planning and learned dynamics | `MPCPlannerBase`, `CEMPlanner` and `DreamerModelLoss` | Follow-up after stable model and batch APIs |
| Trainers, evaluation and logging | `Trainer`, algorithm trainers, `Logger` and env/video/CSV helpers | Ruby training script, checkpoints, repeatable evaluation and reports |
| Multi-agent, LLM and VLA | `QMixerLoss`, `GRPOLoss`, `RewardModelLoss`, `SFTLoss` and VLA subpackages | Multi-agent pilot in `0.8.0`. LLM and VLA features need separate backend and scope review. |

Additional examples are [under sota-implementations](https://github.com/pytorch/rl/tree/0645ec16fa5d36c79b69d1b5e54979a40dd6dce4/sota-implementations). They include Dreamer v3, decision transformer, GAIL, RND, IMPALA, TQC, REDQ and offline-to-online training.

## Po polsku

[Indeks TSV](torchrl-public-api.tsv) zawiera 2 865 pozycji. Każdy wiersz opisuje moduł, nazwę, rodzaj, plik źródłowy i jego numer wiersza. Indeks obejmuje deklaracje publiczne najwyższego poziomu oraz jawny reeksport z pakietów TorchRL. Pomija metody klas, moduły prywatne, eksport dynamiczny i wiązania C++. Tabela obejmuje środowiska, transformacje, kolektory, bufory, zbiory danych, polityki, funkcje celu, planowanie, logowanie i algorytmy wieloagentowe. Status realizacji w RLearningRuby opisuje [roadmapa](../ROADMAP.md).
