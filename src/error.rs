//! Błędy zwracane przez bibliotekę.

use std::io;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Użycie współrzędnych spoza siatki.
    #[error("Pole ({0}, {1}) jest poza siatką.")]
    OutOfBounds(usize, usize),
    /// Nie można utworzyć siatki o podanej szerokości i wysokości.
    #[error("Nie można utworzyć siatki {0} × {1}.")]
    GridTooLarge(usize, usize),
    /// Wzorzec zawiera nieznany symbol. Wiersze i kolumny są liczone od 1.
    #[error("Nieznany znak {symbol:?}, wiersz {line}, kolumna {column}.")]
    UnknownSymbol {
        symbol: char,
        line: usize,
        column: usize,
    },
    /// Wzorzec nie zawiera żadnych komórek.
    #[error("Wzorzec jest pusty.")]
    EmptyPattern,
    /// Wiersz wzorca ma inną długość niż pierwszy wiersz.
    #[error("Wiersz {line} ma {actual} znaków. Oczekiwano {expected}.")]
    UnevenPatternRow {
        line: usize,
        expected: usize,
        actual: usize,
    },
    /// Wzorzec nie mieści się w siatce przy wklejaniu w punkcie `(x, y)`.
    #[error("Wzorzec nie mieści się przy ({0}, {1}).")]
    PatternDoesNotFit(usize, usize),
    /// Wystąpił błąd podczas odczytu lub zapisu.
    #[error("Błąd wejścia lub wyjścia: {0}")]
    IoError(#[from] io::Error),
    /// Licznik pokoleń osiągnął maksymalną wartość.
    #[error("Licznik pokoleń osiągnął maksymalną wartość.")]
    GenerationOverflow,
}

#[cfg(test)]
mod tests {
    use super::Error;
    use std::error::Error as _;
    use std::io;

    #[test]
    fn io_error_preserves_the_original_error_kind() {
        let error = Error::from(io::Error::from(io::ErrorKind::NotFound));
        let source = error
            .source()
            .and_then(|source| source.downcast_ref::<io::Error>());
        assert!(matches!(source, Some(source) if source.kind() == io::ErrorKind::NotFound));
    }
}
