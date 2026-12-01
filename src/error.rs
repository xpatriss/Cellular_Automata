//! Wszystkie kategorie błędów, które mozna napotkać.

pub enum Error {
    OutOfBounds(usize, usize),
    UnknownSymbol,
    IoError(std::io::Error)
}