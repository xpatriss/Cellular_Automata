use crate::error::Error;
use crate::cell::Cell;
use crate::rule::Neighbourhood;
use crate::rule::Rule;

/// Przechowuje komórki prostokątnej siatki w kolejności wierszy.
struct Grid<C: Cell> {
    width: usize,
    height: usize,
    cells: Vec<C>,
    edge_mode: EdgeMode
}

impl<C: Cell> Grid<C> {
    /// Tworzy siatkę o podanych wymiarach, wypełnioną domyślnym stanem komórek.
    fn new(width: usize, height: usize, edge_mode: EdgeMode) -> Grid<C> {
        Grid {width, height, cells: vec![C::default(); width * height], edge_mode}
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

    /// Zwraca referencję do sąsiada lub None jeśli znajduje się poza siatką.
    fn get_neighbour(&self, neighbour_x: Option<usize>, neighbour_y: Option<usize>) -> Option<&C> {
        match (neighbour_x, neighbour_y) {
            (Some(neighbour_x), Some(neighbour_y)) => {
                // komórka z siatki
                if (neighbour_x < self.width && neighbour_y < self.height) {
                    Some(&self.cells[neighbour_x + neighbour_y * self.width])
                }
                // komórka spoza siatki
                else {
                    None
                }
            }
            // komórka spoza siatki
            _ => {
                None
            }
        }

    }

    /// Zwraca listę stanów wszystkich sąsiadów danej komórki zgodnie z EdgeMode.
    fn neighbours<'a>(&'a self, x: usize, y: usize, neighbourhood: &Neighbourhood, outside: &'a C) -> Vec<&'a C> {
        let offsets = neighbourhood.offsets();
        let mut neighbours = Vec::new();
        for (dx, dy) in offsets {
            let neighbour_x = x.checked_add_signed(dx);
            let neighbour_y = y.checked_add_signed(dy);
            let neighbour = self.get_neighbour(neighbour_x, neighbour_y);
            neighbours.push(match neighbour {
                // komórka z siatki
                Some(neighbour) => neighbour,
                // komórka spoza siatki
                None => {
                    match self.edge_mode {
                        EdgeMode::Dead => &outside,
                        EdgeMode::Wrap => {
                            let wrapped_x = (x as isize + dx).rem_euclid(self.width as isize) as usize;
                            let wrapped_y = (y as isize + dy).rem_euclid(self.height as isize) as usize;
                            (&self.cells[wrapped_x + wrapped_y * self.width])
                        }
                    }
                }
            })
        }
        neighbours
    }
}

/// Określa sposób odczytu sąsiadów poza krawędzią siatki.
enum EdgeMode {
    /// Używa domyślnego stanu komórki poza siatką.
    Dead,
    /// Zawija współrzędne na przeciwną krawędź siatki - siatka jest torusem.
    Wrap
}
