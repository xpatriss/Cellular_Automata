//! Wczytywanie wzorców.

use crate::cell::Cell;
use crate::error::Error;
use crate::grid::{EdgeMode, Grid};

/// Tworzy siatkę z tekstu wzorca, odczytując po jednym znaku na komórkę, zgłasza bład dla
/// nieznanego symbolu.
pub fn parse_pattern<C: Cell>(text: &str) -> Result<Grid<C>, Error> {
    let (width, height) = pattern_dimensions(text)?;
    let mut grid = Grid::new(width, height, EdgeMode::Dead)?;

    for (y, line) in text.lines().enumerate() {
        for (x, symbol) in line.chars().enumerate() {
            let cell = C::from_char(symbol).ok_or(Error::UnknownSymbol {
                symbol,
                line: y + 1,
                column: x + 1,
            })?;
            *grid.get_cell_mut(x, y)? = cell;
        }
    }
    Ok(grid)
}

/// Sprawdza prostokątny kształt wzorca i zwraca jego szerokość oraz wysokość, zgłasza błąd
/// w przypadku pustego wzorca lub wierszy o różnych długościach.
fn pattern_dimensions(text: &str) -> Result<(usize, usize), Error> {
    let mut lines = text.lines();
    let first_line = lines.next().ok_or(Error::EmptyPattern)?;
    let width = first_line.chars().count();
    let mut height = 1;

    for line in lines {
        height += 1;
        let actual = line.chars().count();
        if actual != width {
            return Err(Error::UnevenPatternRow {
                line: height,
                expected: width,
                actual,
            });
        }
    }

    if width == 0 {
        return Err(Error::EmptyPattern);
    }
    Ok((width, height))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::automata::game_of_life::LifeCell;

    #[test]
    fn parses_rectangular_patterns_with_lf_or_crlf() {
        for text in [".##\n#..\n", ".##\r\n#.."] {
            let Ok(grid) = parse_pattern::<LifeCell>(text) else {
                panic!("Oczekiwano poprawnego wzorca");
            };
            assert_eq!(format!("{grid}"), ".##\n#..\n");
        }
    }

    #[test]
    fn rejects_empty_patterns() {
        for text in ["", "\n", "\n\n"] {
            assert!(matches!(parse_pattern::<LifeCell>(text), Err(Error::EmptyPattern)));
        }
    }

    #[test]
    fn reports_the_symbol_and_its_position() {
        let result = parse_pattern::<LifeCell>(".#\n#?");
        assert!(matches!(
            result,
            Err(Error::UnknownSymbol { symbol: '?', line: 2, column: 2 })
        ));
    }

    #[test]
    fn reports_the_width_of_an_uneven_row() {
        let result = parse_pattern::<LifeCell>(".#\n#");
        assert!(matches!(
            result,
            Err(Error::UnevenPatternRow { line: 2, expected: 2, actual: 1 })
        ));
    }
}
