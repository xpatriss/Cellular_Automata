//! Wszystkie kategorie błędów, które mozna napotkać.

pub enum Error {
    /// Użycie współrzędnych spoza siatki.
    OutOfBounds(usize, usize),
    /// Nie można utworzyć siatki o podanej szerokości i wysokości.
    GridTooLarge(usize, usize),
    UnknownSymbol,
    IoError(std::io::Error)
}
