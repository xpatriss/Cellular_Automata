# Cellular Automata

Biblioteka i aplikacja terminalowa do symulacji automatów komórkowych w Ruście.

## Stan projektu

Biblioteka udostępnia cechy `Cell` i `Rule` oraz sąsiedztwa Moore’a i von Neumanna. Można utworzyć siatkę, odczytać i zmienić jej komórki. Bezpośredni dostęp poza siatką zwraca `Error::OutOfBounds`.

Konstruktor siatki zwraca `Error::GridTooLarge`, jeśli wymiary lub liczba komórek przekraczają obsługiwany zakres albo nie można zarezerwować pamięci.

Siatka oblicza następne pokolenie z użyciem podanej reguły. Stany sąsiadów pochodzą z poprzedniego pokolenia. W trybie `Dead` sąsiad spoza siatki ma stan domyślny, a w trybie `Wrap` jego współrzędne zawijają się na przeciwną krawędź.

Siatka implementuje `Display`. Każdy wiersz planszy jest zapisywany jako ciąg znaków odpowiadających stanom komórek.

Generyczny typ `Simulation` przechowuje siatkę, regułę i licznik pokoleń.

Biblioteka implementuje Grę w życie Conwaya i Brian’s Brain z sąsiedztwem Moore’a oraz mrówkę Langtona z sąsiedztwem von Neumanna.

Parser zamienia tekst wzorca na prostokątną siatkę. Zwraca błąd dla pustego wzorca, wierszy o różnej długości oraz nieznanego znaku z numerem wiersza i kolumny.

Wzorzec można wkleić do większej siatki we wskazanym miejscu. Jeśli nie mieści się w całości, operacja zwraca `Error::PatternDoesNotFit` przed zapisem komórek.

W katalogu `pliki wzorców/` są przykładowe plansze startowe dołączone do polecenia.


## Struktura projektu

| Plik | Odpowiedzialność |
| --- | --- |
| `src/lib.rs` | Deklaracje modułów biblioteki. |
| `src/main.rs` | Argumenty wiersza poleceń, główna pętla i wyświetlanie kolejnych pokoleń. |
| `src/cell.rs` | Cecha `Cell` opisująca stan komórki i jego zapis znakowy. |
| `src/rule.rs` | Cecha `Rule` i enum `Neighbourhood`. |
| `src/grid.rs` | Siatka, tryby krawędzi, obliczanie pokoleń, formatowanie planszy i wklejanie wzorców. |
| `src/simulation.rs` | Stan symulacji, wybrana reguła i licznik pokoleń. |
| `src/pattern.rs` | Parsowanie tekstowych wzorców. |
| `src/error.rs` | Typ błędów zwracanych przez bibliotekę. |

Implementacje trzech automatów znajdują się w `src/automata/`. Każdy moduł zawiera typ komórki i regułę danego automatu.

## Kompilacja i testy

W katalogu `projekt1` sprawdź kompilację poleceniem `cargo check`, a testy uruchom poleceniem `cargo test`.

Testy biblioteki sprawdzają reguły trzech automatów, oba tryby krawędzi, błędy siatki i parsera, formatowanie i wklejanie planszy. Test blinkera łączy odczyt wzorca, wklejanie i obliczanie dwóch pokoleń.

## Do uzupełnienia przed oddaniem

- Opis funkcjonalności wykraczających poza polecenie, jeśli powstaną.
- Wybór ulubionego modułu i uzasadnienie.
