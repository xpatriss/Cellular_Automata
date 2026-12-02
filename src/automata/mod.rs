//! Implementacje poszczególnych automatów komórkowych.

pub mod game_of_life;
pub mod brians_brain;
pub mod langtons_ant;

#[cfg(test)]
mod tests {
    use super::{brians_brain::BrainCell, game_of_life::LifeCell, langtons_ant::AntCell};
    use crate::{cell::Cell, pattern::parse_pattern};

    fn check_fixture<C: Cell>(text: &str, expected: &str) {
        let Ok(grid) = parse_pattern::<C>(text) else {
            panic!("Oczekiwano poprawnego wzorca automatu");
        };
        assert_eq!(format!("{grid}"), expected);
    }

    #[test]
    fn parses_supplied_patterns_for_all_three_automata() {
        check_fixture::<LifeCell>(
            include_str!("../../pliki wzorców/life_glider.txt"),
            ".#.\n..#\n###\n",
        );
        check_fixture::<BrainCell>(include_str!("../../pliki wzorców/brain_block.txt"), "##\n##\n");
        check_fixture::<AntCell>(include_str!("../../pliki wzorców/ant_single.txt"), "^\n");
    }
}
