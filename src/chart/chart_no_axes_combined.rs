use crate::{Icon, Layer::*};

pub fn chart_no_axes_combined() -> Icon {
    Icon::new(&[
        Line("M12 16v5"),
        Line("M16 14.639V21"),
        Line("M20 10.656V21"),
        Line("m22 3-8.646 8.646a.5.5 0 0 1-.708 0L9.354 8.354a.5.5 0 0 0-.707 0L2 15"),
        Line("M4 18.463V21"),
        Line("M8 14.656V21"),
    ])
}
