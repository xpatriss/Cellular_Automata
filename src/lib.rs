//! Biblioteka do symulacji automatów komórkowych.

extern crate core;

pub mod cell;
pub mod rule;
mod grid;
mod simulation;
mod pattern;
mod error;
pub mod automata;

pub use error::Error;
pub use grid::{EdgeMode, Grid};
pub use simulation::{BoardOptions, Simulation};

#[cfg(test)]
mod tests {
    use crate::automata::game_of_life::{LifeCell, LifeRule};
    use crate::grid::{EdgeMode, Grid};
    use crate::pattern::parse_pattern;

    #[test]
    fn pasted_blinker_returns_to_its_original_state_after_two_steps() {
        let text = include_str!("../pliki wzorców/life_blinker.txt");
        let Ok(pattern) = parse_pattern::<LifeCell>(text) else {
            panic!("Oczekiwano poprawnego wzorca blinkera");
        };
        let Ok(mut grid) = Grid::new(5, 5, EdgeMode::Dead) else {
            panic!("Oczekiwano poprawnej siatki");
        };
        assert!(grid.paste(&pattern, 1, 1).is_ok());
        assert_eq!(format!("{grid}"), ".....\n.....\n.###.\n.....\n.....\n");

        assert!(grid.step(&LifeRule).is_ok());
        assert_eq!(format!("{grid}"), ".....\n..#..\n..#..\n..#..\n.....\n");
        assert!(grid.step(&LifeRule).is_ok());
        assert_eq!(format!("{grid}"), ".....\n.....\n.###.\n.....\n.....\n");
    }
}
