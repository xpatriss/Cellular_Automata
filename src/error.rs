//! Błędy zwracane przez bibliotekę.

pub enum Error {
    /// Użycie współrzędnych spoza siatki.
    OutOfBounds(usize, usize),
    /// Nie można utworzyć siatki o podanej szerokości i wysokości.
    GridTooLarge(usize, usize),
    /// Wzorzec zawiera nieznany symbol. Wiersze i kolumny są liczone od 1.
    UnknownSymbol {
        symbol: char,
        line: usize,
        column: usize,
    },
    /// Wzorzec nie zawiera żadnych komórek.
    EmptyPattern,
    /// Wiersz wzorca ma inną długość niż pierwszy wiersz.
    UnevenPatternRow {
        line: usize,
        expected: usize,
        actual: usize,
    },
    PatternDoesNotFit(usize, usize),
    IoError(std::io::Error)
}

#[cfg(test)]
mod tests {
    use super::Error;
    use std::io;

    #[test]
    fn io_error_preserves_the_original_error_kind() {
        let error = Error::IoError(io::Error::from(io::ErrorKind::NotFound));
        assert!(matches!(error, Error::IoError(source) if source.kind() == io::ErrorKind::NotFound));
    }
}
