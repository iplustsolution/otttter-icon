use crate::{Icon, Layer::*};

pub fn chart_gantt() -> Icon {
    Icon::new(&[
        Line("M10 6h8"),
        Line("M12 16h6"),
        Line("M3 3v16a2 2 0 0 0 2 2h16"),
        Line("M8 11h7"),
    ])
}
