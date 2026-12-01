use crate::{Icon, Layer::*};

pub fn pound_sterling() -> Icon {
    Icon::new(&[
        Line("M17 18a2 2 0 01-2 2H5a3 3 0 003-3V8a4 4 0 018 0"),
        Line("M6 12h7"),
    ])
}
