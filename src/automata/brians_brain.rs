//! Stany komórek i reguła automatu Brian’s Brain.

use crate::cell::{Cell, Colour};
use crate::rule::{Neighbourhood, Rule};
use crate::{BoardOptions, Error, Simulation};

#[derive(Clone, PartialEq, Default)]
pub enum BrainCell {
    #[default]
    Off,
    On,
    Dying
}

impl Cell for BrainCell{
    fn from_char(c: char) -> Option<BrainCell> {
        match c {
            '.' => Some(BrainCell::Off),
            '#' => Some(BrainCell::On),
            'o' => Some(BrainCell::Dying),
            _ => None
        }
    }
    fn to_char(&self) -> char {
        match self {
            BrainCell::Off => '.',
            BrainCell::On => '#',
            BrainCell::Dying => 'o'
        }
    }

    fn colour(&self) -> Colour {
        match self {
            BrainCell::Off => Colour::Grey,
            BrainCell::On => Colour::Cyan,
            BrainCell::Dying => Colour::Yellow,
        }
    }
}
pub struct BrainRule;

/// Rozpoczyna symulację automatu Brian’s Brain.
pub fn start(options: &BoardOptions<'_>) -> Result<Simulation<BrainCell, BrainRule>, Error> {
    Simulation::prepare(options, BrainRule, |grid| {
        grid.fill_randomly(|value| match value % 4 {
            0 => BrainCell::On,
            1 => BrainCell::Dying,
            _ => BrainCell::Off,
        });
    })
}

impl Rule<BrainCell> for BrainRule {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, cell: &BrainCell, neighbours: &[&BrainCell]) -> BrainCell {
        let on_count = neighbours
            .iter()
            .copied()
            .filter(|&cell| cell == &BrainCell::On)
            .count();
        match (cell, on_count) {
            (BrainCell::Off, 2) => BrainCell::On,
            (BrainCell::On, _) => BrainCell::Dying,
            (BrainCell::Dying, _) => BrainCell::Off,
            (BrainCell::Off, _) => BrainCell::Off,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{EdgeMode, Grid};

    #[test]
    fn off_cell_with_two_on_neighbours_turns_on() {
        let off = BrainCell::Off;
        let on = BrainCell::On;
        let neighbours = [&on, &on, &off, &off, &off, &off, &off, &off];

        let next = BrainRule.next_state(&off, &neighbours);

        assert!(next == BrainCell::On);
    }

    #[test]
    fn on_cell_becomes_dying() {
        let off = BrainCell::Off;
        let on = BrainCell::On;
        let neighbours = [&on, &on, &off, &off, &off, &off, &off, &off];

        let next = BrainRule.next_state(&on, &neighbours);

        assert!(next == BrainCell::Dying);
    }

    #[test]
    fn dying_cell_turns_off() {
        let off = BrainCell::Off;
        let on = BrainCell::On;
        let neighbours = [&on, &on, &off, &off, &off, &off, &off, &off];

        let next = BrainRule.next_state(&BrainCell::Dying, &neighbours);

        assert!(next == BrainCell::Off);
    }

    #[test]
    fn off_cell_with_one_on_and_one_dying_neighbour_stays_off() {
        let off = BrainCell::Off;
        let on = BrainCell::On;
        let dying = BrainCell::Dying;
        let neighbours = [&on, &dying, &off, &off, &off, &off, &off, &off];

        let next = BrainRule.next_state(&off, &neighbours);

        assert!(next == BrainCell::Off);
    }

    #[test]
    fn off_cell_with_three_on_neighbours_stays_off() {
        let off = BrainCell::Off;
        let on = BrainCell::On;
        let neighbours = [&on, &on, &on, &off, &off, &off, &off, &off];

        let next = BrainRule.next_state(&off, &neighbours);

        assert!(next == BrainCell::Off);
    }

    #[test]
    fn brain_cell_uses_expected_default_and_symbols() {
        assert!(BrainCell::default() == BrainCell::Off);

        for (symbol, cell) in [
            ('.', BrainCell::Off),
            ('#', BrainCell::On),
            ('o', BrainCell::Dying),
        ] {
            assert_eq!(cell.to_char(), symbol);
            assert!(BrainCell::from_char(symbol) == Some(cell));
        }

        assert!(BrainCell::from_char('?').is_none());
    }

    #[test]
    fn brain_generation_changes_with_the_edge_mode() {
        for (mode, expected) in [
            (EdgeMode::Dead, ".#o\n.#o\n...\n"),
            (EdgeMode::Wrap, "##o\n##o\n###\n"),
        ] {
            let Ok(mut grid) = Grid::new(3, 3, mode) else {
                panic!("Nie udało się utworzyć siatki testowej");
            };
            for y in 0..2 {
                let Ok(cell) = grid.get_cell_mut(2, y) else {
                    panic!("Nie udało się ustawić komórki testowej");
                };
                *cell = BrainCell::On;
            }

            assert!(grid.step(&BrainRule).is_ok());
            assert_eq!(format!("{grid}"), expected);
        }
    }
}
