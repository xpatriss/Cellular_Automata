/// Opisuje stan komórki i jego reprezentację znakową.
pub trait Cell: Clone + PartialEq + Default {
    /// Odczytuje stan komórki ze znaku, zwracając None dla nieznanego symbolu.
    fn from_char(sign: char) -> Option<Self>;

    /// Zwraca znak odpowiadający stanowi komórki.
    fn to_char(&self) -> char;
}