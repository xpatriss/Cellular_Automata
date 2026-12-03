//! Stan pojedynczej symulacji automatu komórkowego.

use crate::cell::Cell;
use crate::error::Error;
use crate::grid::{EdgeMode, Grid};
use crate::pattern::load_pattern;
use crate::rule::Rule;
use std::path::Path;

/// Określa wymiary, tryb krawędzi i opcjonalny plik wzorca planszy startowej.
pub struct BoardOptions<'a> {
    pub width: usize,
    pub height: usize,
    pub edge_mode: EdgeMode,
    pub pattern: Option<&'a Path>,
}

/// Przechowuje siatkę, regułę i licznik pokoleń symulacji.
pub struct Simulation<C: Cell, R: Rule<C>> {
    grid: Grid<C>,
    rule: R,
    generation_counter: usize,
}

impl<C: Cell, R: Rule<C>> Simulation<C, R> {
    /// Przygotowuje planszę z wyśrodkowanym wzorcem albo losowymi komórkami.
    pub(crate) fn prepare(
        options: &BoardOptions<'_>,
        rule: R,
        randomize: impl FnOnce(&mut Grid<C>),
    ) -> Result<Self, Error> {
        let mut grid = Grid::new(options.width, options.height, options.edge_mode)?;
        if let Some(path) = options.pattern {
            let pattern = load_pattern(path)?;
            grid.paste_centered(&pattern)?;
        } else {
            randomize(&mut grid);
        }
        Ok(Self {
            grid,
            rule,
            generation_counter: 0,
        })
    }

    /// Oblicza następne pokolenie i zwiększa licznik po udanym kroku.
    pub fn step(&mut self) -> Result<(), Error> {
        let generation = self
            .generation_counter
            .checked_add(1)
            .ok_or(Error::GenerationOverflow)?;
        self.grid.step(&self.rule)?;
        self.generation_counter = generation;
        Ok(())
    }

    /// Zwraca bieżącą planszę.
    pub fn grid(&self) -> &Grid<C> {
        &self.grid
    }

    /// Zwraca numer bieżącego pokolenia.
    pub fn generation(&self) -> usize {
        self.generation_counter
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::automata::game_of_life::{LifeCell, LifeRule};
    use crate::pattern::parse_pattern;
    use crate::rule::Neighbourhood;

    #[test]
    fn simulation_holds_its_grid_rule_and_generation_number() {
        let Ok(grid) = parse_pattern::<LifeCell>(".#\n#.") else {
            panic!("Oczekiwano poprawnej siatki");
        };
        let simulation = Simulation {
            grid,
            rule: LifeRule,
            generation_counter: 4,
        };

        assert_eq!(format!("{}", simulation.grid), ".#\n#.\n");
        assert!(matches!(
            simulation.rule.neighbourhood(),
            Neighbourhood::Moore
        ));
        assert_eq!(simulation.generation_counter, 4);
    }

    #[test]
    fn generation_overflow_preserves_the_grid() {
        let grid = parse_pattern::<LifeCell>("###").expect("Oczekiwano poprawnej siatki");
        let mut simulation = Simulation {
            grid,
            rule: LifeRule,
            generation_counter: usize::MAX,
        };

        assert!(matches!(simulation.step(), Err(Error::GenerationOverflow)));
        assert_eq!(format!("{}", simulation.grid()), "###\n");
        assert_eq!(simulation.generation(), usize::MAX);
    }
}
