# Podręcznik użytkownika RLearningRuby

## Instalacja ze źródeł

Zainstaluj MRI Ruby 3.3 lub nowsze wraz z nagłówkami, Bundlera, stabilny Rust, kompilator C, Make i libclang. Sklonuj [RLearningRuby](https://github.com/InzLukaszFuszara/RLearningRuby) i wykonaj w katalogu repozytorium:

```sh
bundle install
bundle exec rake compile
bundle exec ruby -Ilib examples/discounted_returns.rb
```

## Pierwszy skrypt

Zapisz przykład jako `experiment.rb`. Uruchom go poleceniem `bundle exec ruby -Ilib experiment.rb`.

```ruby
require 'rlearning_ruby'

rewards = [1, 2, 3]
p RLearningRuby.discounted_returns(rewards, gamma: 0.5)
```

Wynik to `[2.75, 3.5, 3.0]`. Podaj nagrody w kolejności przejść pełnego epizodu. Dyskonto `0` daje nagrodę natychmiastową. Dyskonto `1` daje sumę nagród od bieżącego przejścia do końca. Pusty epizod daje `[]`.

## Rozwiązywanie problemów

| Objaw | Rozwiązanie |
| --- | --- |
| Ruby nie ładuje rozszerzenia | Uruchom `bundle exec rake compile`, a potem skrypt w tym samym MRI. |
| Kompilacja nie widzi libclang | Zainstaluj libclang albo wskaż jego katalog w `LIBCLANG_PATH`. |
| `ArgumentError` | Sprawdź, czy nagrody są skończone, a `gamma:` należy do przedziału od `0` do `1`. |
| `RangeError` | Zmniejsz wartości nagród, aby suma mieściła się w zakresie `f64`. |

## Konfiguracja zewnętrznej aplikacji NeuralRuby

Ustaw ścieżkę do zainstalowanego NeuralRuby. Bash na Linuxie:

```bash
export NEURALRUBY_EXECUTABLE="/opt/NeuralRuby/NeuralRuby.AppImage"
cargo run --locked -p rlearningruby -- neuralruby-path
```

PowerShell na Windows:

```powershell
$env:NEURALRUBY_EXECUTABLE = 'C:\Program Files\NeuralRuby\NeuralRuby.exe'
cargo run --locked -p rlearningruby -- neuralruby-path
```

Użyj `cargo run --locked -p rlearningruby -- neuralruby --`, dodając argumenty obsługiwane przez zainstalowaną wersję NeuralRuby. Uruchamianie skryptów przez aplikację wymaga udokumentowanego interfejsu NeuralRuby. Zwroty epizodu liczy rdzeń RL na CPU. Tensory, sieci i trening korzystają z publicznego API NeuralRuby zgodnie z [roadmapą](https://github.com/InzLukaszFuszara/RLearningRuby/blob/main/ROADMAP.md#po-polsku).

Planowane pliki do pobrania to własny AppImage i EXE RLearningRuby. Zgodną wersję NeuralRuby instaluje się osobno. [Wydania RLearningRuby](https://github.com/InzLukaszFuszara/RLearningRuby/releases)

Dokumentacja jest na licencji CC BY-SA 4.0. Autorstwo należy przypisać zespołowi RLearningRuby Contributors. [Licencja](https://github.com/InzLukaszFuszara/RLearningRuby/blob/main/LICENSES/CC-BY-SA-4.0.txt)
