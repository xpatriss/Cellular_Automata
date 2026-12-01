use crate::error::Error;
use crate::cell::Cell;
use crate::rule::Neighbourhood;
use crate::rule::Rule;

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
    fn new(width: usize, height: usize, edge_mode: EdgeMode) -> Result<Self, Error> {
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
    fn get_cell(&self, x: usize, y: usize) -> Result<&C, Error> {
        if x >= self.width || y >= self.height {
            Err(Error::OutOfBounds(x, y))
        }
        else {
            Ok(&self.cells[x + y * self.width])
        }
    }

    /// Zwraca mutowalną referencję do komórki lub `Error::OutOfBounds(x, y)` dla
    /// współrzędnych spoza siatki.
    fn get_cell_mut(&mut self, x: usize, y: usize) -> Result<&mut C, Error> {
        if x >= self.width || y >= self.height {
            Err(Error::OutOfBounds(x, y))
        }
        else {
            Ok(&mut self.cells[x + y * self.width])
        }
    }

    /// Oblicza jedno pokolenie z użyciem 'Rule', aktualizuje grid.
    fn step(&mut self, rule: &impl Rule<C>) -> Result<(), Error> {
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

    /// Zwraca listę stanów wszystkich sąsiadów danej komórki zgodnie z EdgeMode.
    fn neighbours<'a>(&'a self, x: usize, y: usize, neighbourhood: &Neighbourhood, outside: &'a C) -> Vec<&'a C> {
        let offsets = neighbourhood.offsets();
        let mut neighbours = Vec::new();
        for (dx, dy) in offsets {
            let neighbour_x = x as isize + dx;
            let neighbour_y = y as isize + dy;
            if neighbour_x < self.width as isize && neighbour_x >= 0 && neighbour_y < self.height as isize && neighbour_y >= 0 {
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
}

/// Wypisuje siatkę stanów (jedna linia znaków na wiersz).
impl<C: Cell> std::fmt::Display for Grid<C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.height {
            for x in 0..self.width {
                write!(f, "{}", self.cells[x + y * self.width].to_char())?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

/// Określa sposób odczytu sąsiadów poza krawędzią siatki.
enum EdgeMode {
    /// Używa domyślnego stanu komórki poza siatką.
    Dead,
    /// Zawija współrzędne na przeciwną krawędź siatki - siatka jest torusem.
    Wrap
}
