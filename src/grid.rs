//! Prostokątna siatka, tryby krawędzi i obliczanie pokoleń.

use crate::error::Error;
use crate::cell::Cell;
use crate::rule::Neighbourhood;
use crate::rule::Rule;
use std::hash::{BuildHasher, RandomState};

/// Przechowuje komórki prostokątnej siatki w kolejności wierszy.
pub struct Grid<C: Cell> {
    width: usize,
    height: usize,
    cells: Vec<C>,
    edge_mode: EdgeMode
}

impl<C: Cell> Grid<C> {
    /// Tworzy siatkę o podanych wymiarach, wypełnioną domyślnym stanem komórek.
    ///
    /// Zwraca `Error::GridTooLarge`, jeśli podane wymiary przekraczają zakres
    /// lub nie można zarezerwować pamięci dla wszystkich komórek.
    pub fn new(width: usize, height: usize, edge_mode: EdgeMode) -> Result<Self, Error> {
        if width > isize::MAX as usize || height > isize::MAX as usize {
            return Err(Error::GridTooLarge(width, height));
        }
        let cell_count = match width.checked_mul(height) {
            Some(x) => x,
            None => return Err(Error::GridTooLarge(width, height))
        };
        let mut cells = Vec::new();
        cells
            .try_reserve_exact(cell_count)
            .map_err(|_| Error::GridTooLarge(width, height))?;
        cells.resize_with(cell_count, C::default);

        Ok(Self {
            width,
            height,
            cells,
            edge_mode,
        })
    }

    /// Zwraca referencję do komórki lub `Error::OutOfBounds(x, y)` dla współrzędnych
    /// spoza siatki.
    pub fn get_cell(&self, x: usize, y: usize) -> Result<&C, Error> {
        if x >= self.width || y >= self.height {
            Err(Error::OutOfBounds(x, y))
        }
        else {
            Ok(&self.cells[x + y * self.width])
        }
    }

    /// Zwraca mutowalną referencję do komórki lub `Error::OutOfBounds(x, y)` dla
    /// współrzędnych spoza siatki.
    pub fn get_cell_mut(&mut self, x: usize, y: usize) -> Result<&mut C, Error> {
        if x >= self.width || y >= self.height {
            Err(Error::OutOfBounds(x, y))
        }
        else {
            Ok(&mut self.cells[x + y * self.width])
        }
    }

    /// Oblicza jedno pokolenie z użyciem 'Rule', zastępuje siatkę następnym pokoleniem.
    pub fn step(&mut self, rule: &impl Rule<C>) -> Result<(), Error> {
        let mut new_cells = Vec::new();
        let neighbourhood = rule.neighbourhood();
        let outside = C::default();
        for y in 0..self.height {
            for x in 0..self.width {
                let cell = self.get_cell(x, y)?;
                let neighbours = self.neighbours(x, y, &neighbourhood, &outside);
                let new_cell = rule.next_state(cell, &neighbours);
                new_cells.push(new_cell);
            }
        }
        self.cells = new_cells;
        Ok(())
    }

    /// Wkleja wzorzec na środku siatki.
    pub(crate) fn paste_centered(&mut self, pattern: &Self) -> Result<(), Error> {
        let x = self.width.saturating_sub(pattern.width) / 2;
        let y = self.height.saturating_sub(pattern.height) / 2;
        self.paste(pattern, x, y)
    }

    /// Wypełnia siatkę stanami wybranymi na podstawie losowych liczb.
    pub(crate) fn fill_randomly(&mut self, sample: impl Fn(u64) -> C) {
        let random = RandomState::new();
        for (index, cell) in self.cells.iter_mut().enumerate() {
            *cell = sample(random.hash_one(index));
        }
    }

    /// Zwraca mutowalną referencję do losowo wybranej komórki.
    pub(crate) fn random_cell_mut(&mut self) -> Option<&mut C> {
        let index = (RandomState::new().hash_one(0) as usize).checked_rem(self.cells.len())?;
        self.cells.get_mut(index)
    }

    /// Zwraca listę stanów wszystkich sąsiadów danej komórki zgodnie z EdgeMode.
    fn neighbours<'a>(&'a self, x: usize, y: usize, neighbourhood: &Neighbourhood, outside: &'a C) -> Vec<&'a C> {
        let offsets = neighbourhood.offsets();
        let mut neighbours = Vec::new();
        for (dx, dy) in offsets {
            let neighbour_x = x as isize + dx;
            let neighbour_y = y as isize + dy;
            if (0..self.width as isize).contains(&neighbour_x)
                && (0..self.height as isize).contains(&neighbour_y){
                neighbours.push(&self.cells[neighbour_x as usize + neighbour_y as usize * self.width])
            }
            else {
                neighbours.push(match self.edge_mode {
                    EdgeMode::Dead => outside,
                    EdgeMode::Wrap => {
                        let wrapped_x = (neighbour_x).rem_euclid(self.width as isize) as usize;
                        let wrapped_y = (neighbour_y).rem_euclid(self.height as isize) as usize;
                        &self.cells[wrapped_x + wrapped_y * self.width]
                    }
                })
            }
        }
        neighbours
    }

    /// Wkleja siatkę 'pattern' do obecnej siatki, punkt (0, 0) z 'pattern' zostaje wklejony
    /// w miejsce (x, y) w self.
    pub(crate) fn paste(&mut self, pattern: &Self, x: usize, y: usize) -> Result<(), Error> {
        let end_x = match x.checked_add(pattern.width) {
            Some(end) => end,
            None => return Err(Error::PatternDoesNotFit(x, y)),
        };
        let end_y = match y.checked_add(pattern.height) {
            Some(end) => end,
            None => return Err(Error::PatternDoesNotFit(x, y)),
        };
        if end_x > self.width || end_y > self.height {
            return Err(Error::PatternDoesNotFit(x, y));
        }
        for dy in 0..pattern.height {
            for dx in 0..pattern.width {
                *self.get_cell_mut(x + dx, y + dy)? = pattern.get_cell(dx, dy)?.clone();
            }
        }
        Ok(())
    }
}

/// Wypisuje siatkę po jednym symbolu na komórkę. Format `{:#}` dodaje kolory ANSI.
impl<C: Cell> std::fmt::Display for Grid<C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.height {
            for x in 0..self.width {
                let cell = &self.cells[x + y * self.width];
                let symbol = cell.to_char();
                if f.alternate() {
                    write!(f, "\x1b[{}m{symbol}\x1b[0m", cell.colour() as u8)?;
                } else {
                    write!(f, "{symbol}")?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

/// Określa sposób odczytu sąsiadów poza krawędzią siatki.
#[derive(Clone, Copy)]
pub enum EdgeMode {
    /// Używa domyślnego stanu komórki poza siatką.
    Dead,
    /// Zawija współrzędne na przeciwną krawędź siatki - siatka jest torusem.
    Wrap
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::automata::{brians_brain::BrainCell, game_of_life::LifeCell, langtons_ant::AntCell};
    use crate::pattern::parse_pattern;

    fn new_grid(width: usize, height: usize, mode: EdgeMode) -> Grid<LifeCell> {
        let Ok(grid) = Grid::new(width, height, mode) else {
            panic!("Oczekiwano poprawnej siatki");
        };
        grid
    }

    fn life_pattern(text: &str) -> Grid<LifeCell> {
        let Ok(pattern) = parse_pattern(text) else {
            panic!("Oczekiwano poprawnego wzorca");
        };
        pattern
    }

    #[test]
    fn creates_and_displays_default_cells() {
        let grid = new_grid(3, 2, EdgeMode::Dead);
        assert_eq!((grid.width, grid.height), (3, 2));
        assert_eq!(format!("{grid}"), "...\n...\n");
    }

    #[test]
    fn displays_colours_for_all_automata_in_alternate_format() -> Result<(), Error> {
        let life = parse_pattern::<LifeCell>(".#")?;
        let brain = parse_pattern::<BrainCell>(".#o")?;
        let ant = parse_pattern::<AntCell>(".#^d")?;

        assert_eq!(format!("{life:#}"), "\x1b[90m.\x1b[0m\x1b[32m#\x1b[0m\n");
        assert_eq!(
            format!("{brain:#}"),
            "\x1b[90m.\x1b[0m\x1b[36m#\x1b[0m\x1b[33mo\x1b[0m\n"
        );
        assert_eq!(
            format!("{ant:#}"),
            "\x1b[90m.\x1b[0m\x1b[36m#\x1b[0m\x1b[33m^\x1b[0m\x1b[33md\x1b[0m\n"
        );
        assert_eq!(format!("{brain}"), ".#o\n");
        Ok(())
    }

    #[test]
    fn reads_updates_and_checks_coordinates() {
        let mut grid = new_grid(3, 2, EdgeMode::Wrap);
        let Ok(cell) = grid.get_cell_mut(2, 1) else {
            panic!("Oczekiwano komórki wewnątrz siatki");
        };
        *cell = LifeCell::Live;

        assert!(matches!(grid.get_cell(2, 1), Ok(LifeCell::Live)));
        assert!(matches!(grid.get_cell(3, 0), Err(Error::OutOfBounds(3, 0))));
        assert!(matches!(grid.get_cell_mut(0, 2), Err(Error::OutOfBounds(0, 2))));
    }

    #[test]
    fn rejects_oversized_dimensions_cell_count_and_capacity() {
        let signed_max = isize::MAX as usize;
        for (width, height) in [(usize::MAX, 1), (1, usize::MAX), (signed_max, 3), (signed_max, 2)] {
            let result = Grid::<LifeCell>::new(width, height, EdgeMode::Dead);
            assert!(matches!(result, Err(Error::GridTooLarge(w, h)) if (w, h) == (width, height)));
        }
    }

    #[test]
    fn collects_neighbours_in_both_edge_modes() {
        let pattern = life_pattern(".##\n#..");
        let outside = LifeCell::default();
        for (mode, expected) in [(EdgeMode::Dead, "..##"), (EdgeMode::Wrap, "####")] {
            let mut grid = new_grid(3, 2, mode);
            assert!(grid.paste(&pattern, 0, 0).is_ok());

            let neighbours = grid.neighbours(0, 0, &Neighbourhood::VonNeumann, &outside);
            let symbols: String = neighbours.iter().map(|cell| cell.to_char()).collect();
            assert_eq!(symbols, expected);
        }
    }

    #[test]
    fn pastes_all_cells_at_the_right_and_bottom_edge() {
        let mut grid = life_pattern("#....\n.....\n.....\n....#\n.....");
        let pattern = life_pattern("#.\n.#");
        assert!(grid.paste(&pattern, 3, 3).is_ok());
        assert_eq!(format!("{grid}"), "#....\n.....\n.....\n...#.\n....#\n");
        assert_eq!(format!("{pattern}"), "#.\n.#\n");
    }

    #[test]
    fn rejects_placement_before_writing_any_cells() {
        let mut grid = new_grid(5, 5, EdgeMode::Dead);
        let pattern = life_pattern("#.\n.#");
        let before = format!("{grid}");

        for (x, y) in [(4, 3), (3, 4), (usize::MAX, 0), (0, usize::MAX)] {
            let result = grid.paste(&pattern, x, y);
            assert!(matches!(result, Err(Error::PatternDoesNotFit(a, b)) if (a, b) == (x, y)));
            assert_eq!(format!("{grid}"), before);
        }
    }
}
