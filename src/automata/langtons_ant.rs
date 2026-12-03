//! Stany pól i reguła mrówki Langtona.

use crate::cell::{Cell, Colour};
use crate::rule::{Neighbourhood, Rule};
use crate::{BoardOptions, Error, Simulation};

#[derive(Clone, PartialEq, Default)]
pub enum AntCell {
    #[default]
    White,
    Black,
    WhiteUp,
    BlackUp,
    WhiteRight,
    BlackRight,
    WhiteDown,
    BlackDown,
    WhiteLeft,
    BlackLeft
}
impl Cell for AntCell {
    fn from_char(c: char) -> Option<AntCell> {
        match c {
            '.' => Some(AntCell::White),
            '#' => Some(AntCell::Black),
            '^' => Some(AntCell::WhiteUp),
            '>' => Some(AntCell::WhiteRight),
            'v' => Some(AntCell::WhiteDown),
            '<' => Some(AntCell::WhiteLeft),
            'w' => Some(AntCell::BlackUp),
            'd' => Some(AntCell::BlackRight),
            's' => Some(AntCell::BlackDown),
            'a' => Some(AntCell::BlackLeft),
            _ => None
        }
    }
    fn to_char(&self) -> char {
        match self {
            AntCell::White => '.',
            AntCell::Black => '#',
            AntCell::WhiteUp => '^',
            AntCell::WhiteRight => '>',
            AntCell::WhiteDown => 'v',
            AntCell::WhiteLeft => '<',
            AntCell::BlackUp => 'w',
            AntCell::BlackRight => 'd',
            AntCell::BlackDown => 's',
            AntCell::BlackLeft => 'a'
        }
    }

    fn colour(&self) -> Colour {
        match self {
            AntCell::White => Colour::Grey,
            AntCell::Black => Colour::Cyan,
            _ => Colour::Yellow,
        }
    }
}

pub struct AntRule;

/// Rozpoczyna symulację mrówki Langtona.
pub fn start(options: &BoardOptions<'_>) -> Result<Simulation<AntCell, AntRule>, Error> {
    Simulation::prepare(options, AntRule, |grid| {
        grid.fill_randomly(|value| {
            if value % 2 == 0 { AntCell::White } else { AntCell::Black }
        });
        if let Some(cell) = grid.random_cell_mut() {
            *cell = match cell {
                AntCell::Black => AntCell::BlackUp,
                _ => AntCell::WhiteUp,
            };
        }
    })
}

impl Rule<AntCell> for AntRule {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::VonNeumann
    }

    fn next_state(&self, cell: &AntCell, neighbours: &[&AntCell]) -> AntCell {
        use AntCell::*;
        // komórka nie zawiera mrówki -> zachowuje swój kolor, wpp zmiana koloru
        let colour = match cell {
            WhiteUp | WhiteDown | WhiteLeft | WhiteRight | Black => Black,
            BlackUp | BlackDown | BlackLeft | BlackRight | White => White
        };

        // dla każdego sąsiada sprawdzamy, czy zawiera on mrówkę i czy może ona wejść na dane pole
        for (id, &neighbour) in neighbours.iter().enumerate() {
            match (id, neighbour, &colour) {
                // sąsiad (-1, 0) lewy
                (0, WhiteUp | BlackDown, White) => return WhiteRight,
                (0, WhiteUp | BlackDown, Black) => return BlackRight,
                // sąsiad (0, -1) górny
                (1, WhiteRight | BlackLeft, White) => return WhiteDown,
                (1, WhiteRight | BlackLeft, Black) => return BlackDown,
                // sąsiad (0, 1) dolny
                (2, WhiteLeft | BlackRight, White) => return WhiteUp,
                (2, WhiteLeft | BlackRight, Black) => return BlackUp,
                // sąsiad (1, 0) prawy
                (3, WhiteDown | BlackUp, White) => return WhiteLeft,
                (3, WhiteDown | BlackUp, Black) => return BlackLeft,
                _ => {}
            }
        }
        // jeśli wśród sąsiadów nie ma mrówki która przechodzi na nasze pole, zwracamy tylko odpowiedni kolor
        colour
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{EdgeMode, Grid};

    fn new_grid(width: usize, height: usize, mode: EdgeMode) -> Grid<AntCell> {
        let Ok(grid) = Grid::new(width, height, mode) else {
            panic!("Nie udało się utworzyć siatki testowej");
        };
        grid
    }

    fn set_cell(grid: &mut Grid<AntCell>, x: usize, y: usize, state: AntCell) {
        let Ok(cell) = grid.get_cell_mut(x, y) else {
            panic!("Pozycja ({x}, {y}) jest poza siatką testową");
        };
        *cell = state;
    }

    #[test]
    fn ant_cell_uses_expected_default_and_symbols() {
        use AntCell::*;
        assert!(AntCell::default() == White);

        for (symbol, cell) in [
            ('.', White),
            ('#', Black),
            ('^', WhiteUp),
            ('>', WhiteRight),
            ('v', WhiteDown),
            ('<', WhiteLeft),
            ('w', BlackUp),
            ('d', BlackRight),
            ('s', BlackDown),
            ('a', BlackLeft),
        ] {
            assert_eq!(cell.to_char(), symbol);
            assert!(AntCell::from_char(symbol) == Some(cell));
        }

        assert!(AntCell::from_char('?').is_none());
    }

    #[test]
    fn turns_for_every_direction_and_field_colour() {
        for (start, (x, y), flipped, arrives_on_white, arrives_on_black) in [
            ('^', (2, 1), '#', '>', 'd'),
            ('>', (1, 2), '#', 'v', 's'),
            ('v', (0, 1), '#', '<', 'a'),
            ('<', (1, 0), '#', '^', 'w'),
            ('w', (0, 1), '.', '<', 'a'),
            ('d', (1, 0), '.', '^', 'w'),
            ('s', (2, 1), '.', '>', 'd'),
            ('a', (1, 2), '.', 'v', 's'),
        ] {
            for (colour, expected) in [
                (AntCell::White, arrives_on_white),
                (AntCell::Black, arrives_on_black),
            ] {
                let mut grid = new_grid(3, 3, EdgeMode::Dead);
                let ant = AntCell::from_char(start).expect("Oczekiwano symbolu mrówki");
                set_cell(&mut grid, 1, 1, ant);
                set_cell(&mut grid, x, y, colour);

                assert!(grid.step(&AntRule).is_ok());
                assert!(matches!(grid.get_cell(1, 1), Ok(cell) if cell.to_char() == flipped));
                assert!(matches!(grid.get_cell(x, y), Ok(cell) if cell.to_char() == expected));
            }
        }
    }

    #[test]
    fn black_cell_stays_black_when_an_ant_turns_away() {
        let white = AntCell::White;
        let neighbour = AntCell::WhiteDown;
        let neighbours = [&neighbour, &white, &white, &white];

        let next = AntRule.next_state(&AntCell::Black, &neighbours);

        assert!(next == AntCell::Black);
    }

    #[test]
    fn ant_leaves_the_grid_in_dead_mode_and_wraps_in_wrap_mode() {
        for (mode, expected) in [(EdgeMode::Dead, ".#\n"), (EdgeMode::Wrap, ">#\n")] {
            let mut grid = new_grid(2, 1, mode);
            set_cell(&mut grid, 1, 0, AntCell::WhiteUp);

            assert!(grid.step(&AntRule).is_ok());
            assert_eq!(format!("{grid}"), expected);
        }
    }

    #[test]
    fn wrapped_ant_returns_to_its_flipped_cell_on_a_single_cell_grid() {
        let mut grid = new_grid(1, 1, EdgeMode::Wrap);
        set_cell(&mut grid, 0, 0, AntCell::WhiteUp);

        assert!(grid.step(&AntRule).is_ok());
        assert_eq!(format!("{grid}"), "d\n");
    }
}
