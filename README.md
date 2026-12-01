# Cellular Automata

Biblioteka i aplikacja terminalowa do symulacji automatów komórkowych w Ruście. Planowane automaty to Gra w życie Conwaya, Brian’s Brain i mrówka Langtona.

## Stan projektu

Biblioteka udostępnia cechy `Cell` i `Rule` oraz sąsiedztwa Moore’a i von Neumanna. Można utworzyć siatkę, odczytać i zmienić jej komórki. Bezpośredni dostęp poza siatką zwraca `Error::OutOfBounds`.

Konstruktor siatki zwraca `Error::GridTooLarge`, jeśli wymiary lub liczba komórek przekraczają obsługiwany zakres albo nie można zarezerwować pamięci.

Siatka oblicza następne pokolenie z użyciem podanej reguły. Stany sąsiadów pochodzą z poprzedniego pokolenia. W trybie `Dead` sąsiad spoza siatki ma stan domyślny, a w trybie `Wrap` jego współrzędne zawijają się na przeciwną krawędź.

Siatka implementuje `Display`. Każdy wiersz planszy jest zapisywany jako ciąg znaków odpowiadających stanom komórek.

Generyczny typ `Simulation` przechowuje siatkę, regułę i licznik pokoleń.

W katalogu `pliki wzorców/` są przykładowe plansze startowe dołączone do polecenia.


## Struktura projektu

| Plik | Odpowiedzialność |
| --- | --- |
| `src/lib.rs` | Deklaracje modułów biblioteki. |
| `src/main.rs` | Argumenty wiersza poleceń, główna pętla i wyświetlanie kolejnych pokoleń. |
| `src/cell.rs` | Cecha `Cell` opisująca stan komórki i jego zapis znakowy. |
| `src/rule.rs` | Cecha `Rule` i enum `Neighbourhood`. |
| `src/grid.rs` | Siatka, tryby krawędzi, obliczanie pokolenia i formatowanie planszy. |
| `src/simulation.rs` | Stan symulacji, wybrana reguła i licznik pokoleń. |
| `src/pattern.rs` | Odczyt i wklejanie wzorców. |
| `src/error.rs` | Typ błędów zwracanych przez bibliotekę. |

Implementacje trzech automatów trafią do `src/automata/`. Każdy moduł będzie zawierał typ komórki i regułę danego automatu.

## Sprawdzenie kompilacji

W katalogu `projekt1` możesz sprawdzić kompilację poleceniem `cargo check`.

## Do uzupełnienia przed oddaniem

- Opis funkcjonalności wykraczających poza polecenie, jeśli powstaną.
- Wybór ulubionego modułu i uzasadnienie.
