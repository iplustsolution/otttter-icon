use crate::{Icon, Layer::*};

pub fn list_tree() -> Icon {
    Icon::new(&[
        Line("M8 5h13"),
        Line("M13 12h8"),
        Line("M13 19h8"),
        Line("M3 10a2 2 0 0 0 2 2h3"),
        Line("M3 5v12a2 2 0 0 0 2 2h3"),
    ])
}
