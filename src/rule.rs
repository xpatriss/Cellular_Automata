//! Reguły zmiany stanów i rodzaje sąsiedztwa.

use crate::cell::Cell;

/// Określa rodzaj sąsiedztwa.
pub enum Neighbourhood {
    Moore,
    VonNeumann
}
impl Neighbourhood {
    /// Zwraca wektor przesunięć `(dx, dy)` do sąsiadów w kolejności rosnącego `dx`,
    /// a dla tego samego `dx` w kolejności rosnącego `dy`.
    pub fn offsets(&self) -> Vec<(isize, isize)> {
        match self {
            Neighbourhood::VonNeumann => vec![(-1, 0), (0, -1), (0, 1), (1, 0)],
            Neighbourhood::Moore => vec![(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)],
        }
    }
}

/// Opisuje, jak zmieniają się komórki.
pub trait Rule<C: Cell> {
    /// Wybór sąsiedztwa.
    fn neighbourhood(&self) -> Neighbourhood;

    /// Oblicza kolejny stan komórki na podstawie jej aktualnego stanu i stanów jej sąsiadów.
    ///
    /// `neighbours` zawiera stany w kolejności przesunięć zwracanych przez
    /// `Neighbourhood::offsets` dla sąsiedztwa tej reguły, tzn. w kolejności rosnącego dx sąsiada,
    ///  a przy równym dx w kolejności rosnącego dy.
    fn next_state(&self, cell: &C, neighbours: &[&C]) -> C;
}

#[cfg(test)]
mod tests {
    use super::Neighbourhood;

    #[test]
    fn von_neumann_offsets_are_ordered() {
        assert_eq!(
            Neighbourhood::VonNeumann.offsets(),
            [(-1, 0), (0, -1), (0, 1), (1, 0)]
        );
    }

    #[test]
    fn moore_offsets_are_ordered() {
        assert_eq!(
            Neighbourhood::Moore.offsets(),
            [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)]
        );
    }
}
