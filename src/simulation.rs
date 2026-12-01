use crate::cell::Cell;
use crate::rule::Rule;
use crate::grid::Grid;

/// Przechowuje siatkę, regułę i licznik pokoleń symulacji.
struct Simulation <C: Cell, R: Rule<C>> {
    grid: Grid<C>,
    rule: R,
    generation_counter: usize
}