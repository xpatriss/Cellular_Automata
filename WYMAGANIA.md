# Cellular Automata — wymagania i postęp

Lista odpowiada kolejności punktów w [poleceniu](p1.pdf). Każdy punkt odhaczamy po wykonaniu i sprawdzeniu. Testy mają własne pozycje w sekcji 2.6.

**Termin oddania** — 3 grudnia 2026 r. Podstawa daje do 10 pkt. Dodatki liczą się od 8 pkt z podstawy. Łączny limit wynosi 15 pkt, a każdy tydzień opóźnienia obniża go o 5 pkt.

## 2. Wymagana funkcjonalność

### 2.1. Podstawowe cechy · 2 pkt

- [x] **(a) `Cell`** — klonowanie, porównywanie, stan domyślny oraz konwersja stanu na znak i ze znaku.
- [x] **(b) `Neighbourhood`** — warianty `Moore` i `VonNeumann` oraz przesunięcia `(dx, dy)` względem komórki.
- [x] **(c) `Rule<C: Cell>`** — wybór sąsiedztwa i wyznaczenie nowego stanu z bieżącej komórki oraz stanów sąsiadów. Kolejność sąsiadów jest udokumentowana.

### 2.2. Siatka · 2 pkt

- [x] **(a) `Grid<C: Cell>` i `EdgeMode`** — szerokość i wysokość wybierane w trakcie działania. Przy pobieraniu sąsiadów `Dead` używa `C::default()` poza siatką, a `Wrap` zawija na przeciwną krawędź.
- [x] **(b) Dostęp do komórek** — tworzenie siatki, odczyt i zapis. Współrzędne spoza siatki zwracają błąd przy bezpośrednim odczycie i zapisie.
- [x] **(c) Krok siatki** — obliczanie następnego pokolenia z dowolną regułą dla danego typu komórki. Wszystkie odczyty pochodzą z poprzedniego pokolenia.
- [ ] **(d) `Display`** — jeden wiersz znaków na każdy wiersz siatki.
- [ ] **(e) `Simulation`** — struktura generyczna względem typu komórki i reguły, przechowująca siatkę, regułę i licznik pokoleń.

### 2.3. Automaty · 2,5 pkt

Każdy automat ma osobny enum komórki implementujący `Cell` i osobną strukturę implementującą `Rule`.

- [ ] **(a) Conway · 0,75 pkt** — sąsiedztwo Moore’a, martwa komórka `.` i żywa `#`. Urodzenie przy 3 żywych sąsiadach, przeżycie przy 2 lub 3.
- [ ] **(b) Brian’s Brain · 0,75 pkt** — sąsiedztwo Moore’a, stany wyłączony `.`, włączony `#` i umierający `o`. Dokładnie dwóch włączonych sąsiadów włącza wyłączoną komórkę. Włączona staje się umierająca, a umierająca wyłącza się.
- [ ] **(c) Mrówka Langtona · 1 pkt** — sąsiedztwo von Neumanna, kolor pola i opcjonalna mrówka skierowana w jedną z czterech stron. Mrówka skręca w prawo na białym polu lub w lewo na czarnym, zmienia kolor pola i przesuwa się o jedno pole. Komórka docelowa wykrywa wejście mrówki od sąsiada. W trybie `Dead` mrówka znika po wyjściu poza planszę. Znaki to `.` i `#` dla pustych pól oraz `^`, `>`, `v`, `<` dla mrówki na białym polu. Znaki mrówki na czarnym polu są dowolne.

### 2.4. Wczytywanie wzorców · 1 pkt

- [ ] **(a) Parsowanie** — z tekstu powstaje siatka o wymiarach wynikających z pliku. Każda linia to wiersz, a każdy znak to komórka.
- [ ] **(b) Wklejanie** — mniejszą siatkę można skopiować do większej w podanym miejscu.
- [ ] **(c) Błędy wzorca** — nieznany symbol z numerem linii i kolumny, różne długości wierszy, pusty wzorzec i wzorzec niemieszczący się w wybranym miejscu.

### 2.5. Aplikacja terminalowa · 1,5 pkt

- [ ] **(a) Podział kodu** — `main.rs` i jego moduły odpowiadają za argumenty, główną pętlę i wypisywanie. Reszta należy do biblioteki z modułami deklarowanymi w `lib.rs`.
- [ ] **(b) Argumenty** — wybór reguły, pliku wzorca, wymiarów siatki, trybu krawędzi, liczby kroków i opóźnienia między klatkami.
- [ ] **(c) Plansza startowa** — wzorzec jest centrowany na siatce. Przy braku pliku siatka jest wypełniana losowo.
- [ ] **(d) Pętla** — czyszczenie terminala, wypisanie siatki i numeru pokolenia oraz odczekanie zadanego czasu w każdej iteracji.
- [ ] **(e) Błędy** — czytelny komunikat i niezerowy kod wyjścia po błędzie z biblioteki.

### 2.6. Błędy i testy · 1 pkt

- [ ] **(a) `Error`** — warianty dla wszystkich kategorii błędów, w tym współrzędnych poza siatką, wzorców i błędów wejścia i wyjścia. Biblioteka przekazuje błędy, których nie obsługuje sama.
- [ ] **(b) Testy modułów** — testy w każdym napisanym module.
- [ ] **(b) Testy scenariuszy** — każdy z trzech automatów, oba tryby krawędzi i każdy rodzaj błędu mają pokrycie w testach.

### 2.7–2.8. Pliki do oddania

- [x] **`README.md`** — opis struktury projektu.
- [ ] **`README.md`** — opis funkcji wykraczających poza polecenie, jeśli powstaną.
- [ ] **`README.md`** — ulubiony moduł i uzasadnienie wyboru.
- [ ] **`ADDITIONS`** — lista identyfikatorów wykonanych dodatków, po jednym w wierszu.

## 3. Dodatki

- [ ] **`rule_strings` · 2 pkt** — `LifeLike` konfigurowane napisem B/S, np. `B36/S23` w `--rule`. Niepoprawny napis zwraca błąd.
- [ ] **`rle` · 2 pkt** — odczyt i zapis wzorców RLE, wybór formatu przez rozszerzenie pliku lub opcję.
- [ ] **`analysis` · 2 pkt** — wykrywanie układów stałych i oscylatorów z okresem oraz opcja zapisu liczby żywych komórek w każdym pokoleniu do CSV.
- [ ] **`topology` · 2 pkt** — dodatkowa topologia, co najmniej jedna korzystająca z niej reguła i czytelne wyświetlanie w terminalu. Istniejące reguły działają z dotychczasową implementacją.
- [ ] **`colour` · 1 pkt** — kolorowe symbole komórek w terminalu. Kolory określa biblioteka.
- [ ] **`automaton` · 1 pkt** — dodatkowy automat z co najmniej czterema stanami i regułą niewyrażalną w notacji B/S, z wzorcem i opisem w README. Punkty za ten dodatek są przyznawane raz.
- [ ] **`tui` · 3 pkt** — interfejs w `ratatui` i `crossterm`, z pauzą, pojedynczym krokiem, zmianą szybkości i przełączaniem stanów komórek kursorem.
- [ ] **`custom` · 1–3 pkt** — inna funkcja dodatkowa, najlepiej skonsultowana z prowadzącym przed oddaniem.

## 4. Kontrola przed oddaniem

- [ ] Zależności ograniczają się do biblioteki standardowej i bibliotek wskazanych w poleceniu. Dopuszczone są `clap`, `rand`, `thiserror` oraz `ratatui` z `crossterm` dla TUI. Projekt z niedozwolonymi bibliotekami nie będzie sprawdzany.
- [ ] `unwrap`, `expect` i `panic!` występują wyłącznie w testach, jeśli są potrzebne.
- [ ] Stany alternatywne są reprezentowane enumami. Typy komórek nie używają kilku pól `bool` do kodowania stanów.
- [ ] Każdy istotny błąd jest obsłużony albo przekazany wyżej.
- [ ] Każda funkcja ma najwyżej 30 linii.
- [ ] Funkcje pożyczają argumenty tam, gdzie wystarczy pożyczenie, a każde `clone()` jest potrzebne.
- [ ] Kod nie używa `Rc`, `Arc`, `RefCell`, `Mutex`, `std::cell::Cell` ani `unsafe`.
