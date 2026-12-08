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

## Importowanie NeuralRuby w skrypcie

Zainstaluj oba gemy w tym samym Ruby. Jeśli używasz Bundlera, dodaj oba gemy do Gemfile. Zaimportuj `neural_ruby` i `rlearning_ruby`, utwórz jednowymiarowy tensor nagród `:f32` przez `NeuralRuby.tensor` i wywołaj `RLearningRuby.discounted_tensor_returns(rewards, gamma: 0.5)`. Wynik jest tensorem NeuralRuby na tym samym urządzeniu. [Pełny przykład](https://github.com/InzLukaszFuszara/RLearningRuby#use-both-gems-in-a-ruby-script)

## Użycie symulatora RoboticRuby

Zaimportuj `robotic_ruby` i `rlearning_ruby` w jednym skrypcie. RoboticRuby wykonuje krok symulacji, skrypt wyznacza nagrodę ze zwróconego stanu, a `RLearningRuby.discounted_returns` oblicza zwroty. Przykład korzysta ze stanu symulowanego. Przy pracy na kodzie źródłowym najpierw zbuduj rozszerzenie RoboticRuby. [Przykład i polecenia](https://github.com/InzLukaszFuszara/RLearningRuby#use-rlearningruby-with-roboticruby)

## Uruchamianie pakietów diagnostycznych

Uruchom pobrany AppImage lub EXE z argumentem `compatibility` lub `benchmark`. Bez argumentów program sprawdza zgodność. Benchmark mierzy czas obliczeń CPU i operacji adaptera NeuralRuby z transferami. Wynik ma format JSON, a błąd daje niezerowy kod wyjścia. Interpreter można wybrać przez `PATH` lub `RLEARNINGRUBY_RUBY`. Potrzebujesz MRI Ruby 3.3+, obu gemów i działającego Vulkan. W razie potrzeby nadaj plikowi AppImage prawo wykonania przez `chmod +x`. [Wydania RLearningRuby](https://github.com/InzLukaszFuszara/RLearningRuby/releases)

Dokumentacja jest na licencji CC BY-SA 4.0. Autorstwo należy przypisać zespołowi RLearningRuby Contributors. [Licencja](https://github.com/InzLukaszFuszara/RLearningRuby/blob/main/LICENSES/CC-BY-SA-4.0.txt)
