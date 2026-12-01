use crate::{Icon, Layer::*};

pub fn clock_exclamation_point() -> Icon {
    Icon::new(&[
        Line("M12 6v6l4 2"),
        Line("M20 12v5"),
        Line("M20 21h.01"),
        Line("M21.25 8.2A10 10 0 1 0 16 21.16"),
    ])
}
