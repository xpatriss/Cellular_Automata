# Cellular Automata

Biblioteka i aplikacja terminalowa w Ruście do symulacji Gry w życie Conwaya, automatu Brian’s Brain i mrówki Langtona. Wszystkie komórki wyznaczają swój nowy stan na podstawie poprzedniego pokolenia.

## Uruchomienie

W katalogu projektu uruchom `cargo run -- --help`, żeby wyświetlić dostępne opcje. Poniższe polecenie wykonuje dwa kroki Gry w życie na planszy 5 × 5 z blinkerem na środku.

```powershell
cargo run -- --rule life --pattern "pliki wzorców/life_blinker.txt" --width 5 --height 5 --edge dead --steps 2 --delay-ms 300
```

| Opcja | Znaczenie | Wartość domyślna |
| --- | --- | --- |
| `--rule` | `life` dla Gry w życie, `brain` dla Brian’s Brain, `ant` dla mrówki Langtona. | `life` |
| `--pattern` | Ścieżka do pliku tekstowego ze wzorcem wyśrodkowanym na planszy. | Losowa plansza startowa |
| `--width` | Szerokość planszy w komórkach. | `40` |
| `--height` | Wysokość planszy w komórkach. | `20` |
| `--edge` | `dead` używa stanu domyślnego poza planszą, a `wrap` łączy przeciwległe krawędzie. | `dead` |
| `--steps` | Liczba przejść do następnego pokolenia. Wartość `0` pokazuje tylko planszę startową. | `100` |
| `--delay-ms` | Czas między klatkami w milisekundach. | `100` |

Program wyświetla planszę startową jako pokolenie 0, a potem wynik każdego kroku. W interaktywnym terminalu czyści ekran przed każdą klatką.

Dodatek `colour` domyślnie koloruje symbole w interaktywnym terminalu. Kolor każdego stanu określa biblioteka. Przy przekierowaniu wyjścia program wypisuje planszę jako zwykły tekst.

## Wzorce

Plik wzorca zawiera po jednym wierszu planszy w każdej linii i po jednym znaku na komórkę. Wiersze muszą mieć tę samą długość. Przykładowe pliki znajdują się w katalogu [`pliki wzorców`](pliki%20wzorc%C3%B3w/).

| Automat | Znaki stanów |
| --- | --- |
| Gra w życie | `.` oznacza komórkę martwą, `#` żywą. |
| Brian’s Brain | `.` oznacza komórkę wyłączoną, `#` włączoną, `o` umierającą. |
| Mrówka Langtona | `.` i `#` oznaczają białe i czarne pole bez mrówki. `^`, `>`, `v`, `<` oznaczają mrówkę na białym polu skierowaną kolejno w górę, w prawo, w dół i w lewo. Na czarnym polu odpowiadają im `w`, `d`, `s`, `a`. |

## Struktura projektu

| Plik lub katalog | Odpowiedzialność |
| --- | --- |
| `src/lib.rs` | Deklaruje moduły biblioteki i udostępnia jej publiczne typy. |
| `src/cell.rs`, `src/rule.rs` | Definiują cechy `Cell` i `Rule` oraz sąsiedztwa Moore’a i von Neumanna. |
| `src/grid.rs` | Przechowuje komórki, obsługuje krawędzie, oblicza następne pokolenie i formatuje planszę. |
| `src/simulation.rs` | Przygotowuje planszę startową i przechowuje stan symulacji, regułę oraz numer pokolenia. |
| `src/pattern.rs` | Odczytuje pliki wzorców i sprawdza poprawność ich zawartości. |
| `src/automata/` | Zawiera osobny moduł z typem komórki i regułą każdego automatu. |
| `src/error.rs` | Definiuje typ błędów biblioteki i ich komunikaty za pomocą `thiserror`. |
| `src/main.rs` | Parsuje argumenty, uruchamia symulację i wyświetla kolejne pokolenia w terminalu. |
| `tests/cli.rs` | Sprawdza działanie aplikacji przez uruchamianie jej z argumentami. |

## Kompilacja i testy

```powershell
cargo build --locked
cargo test --locked
```

Testy sprawdzają reguły wszystkich automatów, oba tryby krawędzi, odczyt i wklejanie wzorców, błędy biblioteki oraz działanie aplikacji z różnymi argumentami.

## Ulubiony moduł

Moim ulubionym modułem jest moduł langtons_ant, ponieważ ma najciekawsze reguły aktualizowania populacji.
