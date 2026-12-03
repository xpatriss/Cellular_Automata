//! Stany komórek i reguła Gry w życie Conwaya.

use crate::cell::{Cell, Colour};
use crate::rule::{Neighbourhood, Rule};
use crate::{BoardOptions, Error, Simulation};

#[derive(Clone, PartialEq, Default)]
pub enum LifeCell {
    #[default]
    Dead,
    Live
}

impl Cell for LifeCell {
    fn from_char(c: char) -> Option<LifeCell> {
        match c {
            '.' => Some(LifeCell::Dead),
            '#' => Some(LifeCell::Live),
            _ => None
        }
    }
    fn to_char(&self) -> char {
        match self {
            LifeCell::Dead => '.',
            LifeCell::Live => '#'
        }
    }

    fn colour(&self) -> Colour {
        match self {
            LifeCell::Dead => Colour::Grey,
            LifeCell::Live => Colour::Green,
        }
    }
}

pub struct LifeRule;

/// Rozpoczyna symulację Gry w życie Conwaya.
pub fn start(options: &BoardOptions<'_>) -> Result<Simulation<LifeCell, LifeRule>, Error> {
    Simulation::prepare(options, LifeRule, |grid| {
        grid.fill_randomly(|value| {
            if value % 4 == 0 { LifeCell::Live } else { LifeCell::Dead }
        });
    })
}

impl Rule<LifeCell> for LifeRule {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, cell: &LifeCell, neighbours: &[&LifeCell]) -> LifeCell {
        let live_count = neighbours
            .iter()
            .copied()
            .filter(|&cell| cell == &LifeCell::Live)
            .count();
        match (cell, live_count) {
            (_, 3) => LifeCell::Live,
            (LifeCell::Live, 2) => LifeCell::Live,
            (_, _) => LifeCell::Dead,
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{EdgeMode, Grid};

    #[test]
    fn dead_cell_with_three_live_neighbours_becomes_live() {
        let dead = LifeCell::Dead;
        let live = LifeCell::Live;
        let neighbours = [&live, &live, &live, &dead, &dead, &dead, &dead, &dead];

        let next = LifeRule.next_state(&dead, &neighbours);

        assert!(next == LifeCell::Live);
    }

    #[test]
    fn live_cell_with_one_live_neighbours_dies() {
        let dead = LifeCell::Dead;
        let live = LifeCell::Live;
        let neighbours = [&live, &dead, &dead, &dead, &dead, &dead, &dead, &dead];

        let next = LifeRule.next_state(&live, &neighbours);

        assert!(next == LifeCell::Dead);
    }

    #[test]
    fn live_cell_with_two_live_neighbours_survives() {
        let dead = LifeCell::Dead;
        let live = LifeCell::Live;
        let neighbours = [&live, &live, &dead, &dead, &dead, &dead, &dead, &dead];

        let next = LifeRule.next_state(&live, &neighbours);

        assert!(next == LifeCell::Live);
    }

    #[test]
    fn dead_cell_with_two_live_neighbours_stays_dead() {
        let dead = LifeCell::Dead;
        let live = LifeCell::Live;
        let neighbours = [&live, &live, &dead, &dead, &dead, &dead, &dead, &dead];

        let next = LifeRule.next_state(&dead, &neighbours);

        assert!(next == LifeCell::Dead);
    }

    #[test]
    fn live_cell_with_four_live_neighbours_dies() {
        let dead = LifeCell::Dead;
        let live = LifeCell::Live;
        let neighbours = [&live, &live, &live, &live, &dead, &dead, &dead, &dead];

        let next = LifeRule.next_state(&live, &neighbours);

        assert!(next == LifeCell::Dead);
    }

    #[test]
    fn life_cell_uses_expected_default_and_symbols() {
        assert!(LifeCell::default() == LifeCell::Dead);

        for (symbol, cell) in [('.', LifeCell::Dead), ('#', LifeCell::Live)] {
            assert_eq!(cell.to_char(), symbol);
            assert!(LifeCell::from_char(symbol) == Some(cell));
        }

        assert!(LifeCell::from_char('?').is_none());
    }

    #[test]
    fn life_generation_changes_with_the_edge_mode() {
        for (mode, expected) in [
            (EdgeMode::Dead, "...\n.##\n...\n"),
            (EdgeMode::Wrap, "###\n###\n###\n"),
        ] {
            let Ok(mut grid) = Grid::new(3, 3, mode) else {
                panic!("Nie udało się utworzyć siatki testowej");
            };
            for y in 0..3 {
                let Ok(cell) = grid.get_cell_mut(2, y) else {
                    panic!("Nie udało się ustawić komórki testowej");
                };
                *cell = LifeCell::Live;
            }

            assert!(grid.step(&LifeRule).is_ok());
            assert_eq!(format!("{grid}"), expected);
        }
    }
}
