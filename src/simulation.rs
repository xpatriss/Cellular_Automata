//! Stan pojedynczej symulacji automatu komórkowego.

use crate::cell::Cell;
use crate::rule::Rule;
use crate::grid::Grid;

/// Przechowuje siatkę, regułę i licznik pokoleń symulacji.
struct Simulation <C: Cell, R: Rule<C>> {
    grid: Grid<C>,
    rule: R,
    generation_counter: usize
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
        assert!(matches!(simulation.rule.neighbourhood(), Neighbourhood::Moore));
        assert_eq!(simulation.generation_counter, 4);
    }
}
