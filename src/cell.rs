//! Wspólny interfejs komórek wszystkich automatów.

/// Opisuje stan komórki i jego reprezentację znakową.
pub trait Cell: Clone + PartialEq + Default {
    /// Odczytuje stan komórki ze znaku, zwracając None dla nieznanego symbolu.
    fn from_char(sign: char) -> Option<Self>;

    /// Zwraca znak odpowiadający stanowi komórki.
    fn to_char(&self) -> char;
}

#[cfg(test)]
mod tests {
    use super::Cell;
    use crate::automata::{brians_brain::BrainCell, game_of_life::LifeCell, langtons_ant::AntCell};

    fn check_empty_cell<C: Cell>() {
        let empty = C::default();
        let symbol = empty.to_char();
        assert_eq!(symbol, '.');
        assert!(C::from_char(symbol) == Some(empty));
    }

    #[test]
    fn every_automaton_has_a_default_empty_cell() {
        check_empty_cell::<LifeCell>();
        check_empty_cell::<BrainCell>();
        check_empty_cell::<AntCell>();
    }
}
