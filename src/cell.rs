//! Wspólny interfejs komórek wszystkich automatów.

/// Kolor symbolu komórki, zapisany jako kod koloru tekstu ANSI.
#[repr(u8)]
pub enum Colour {
    Default = 39,
    Grey = 90,
    Green = 32,
    Yellow = 33,
    Cyan = 36,
}

/// Opisuje stan komórki i jego reprezentację w terminalu.
pub trait Cell: Clone + PartialEq + Default {
    /// Odczytuje stan komórki ze znaku, zwracając None dla nieznanego symbolu.
    fn from_char(sign: char) -> Option<Self>;

    /// Zwraca znak odpowiadający stanowi komórki.
    fn to_char(&self) -> char;

    /// Zwraca kolor symbolu odpowiadający stanowi komórki.
    fn colour(&self) -> Colour {
        Colour::Default
    }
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
