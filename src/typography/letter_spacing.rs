use crate::{Icon, Layer::*};

pub fn letter_spacing() -> Icon {
    Icon::new(&[
        Shadow("M9 22.3A3 0.6 0 1 1 15 22.3A3 0.6 0 1 1 9 22.3Z"),
        Body("M13.75 11.25L14.5 13L13.5 14L10.5 14L9.5 13L9.75 12.5L10.875 9.75L11.875 8.75L13.125 9.75Z"),
        Line("M15 14H9"),
        Line("M21 3v18"),
        Line("M3 3v18"),
        Line("m8 16 3.453-7.648a.6.6 0 011.094.001L16 16"),
    ])
}
