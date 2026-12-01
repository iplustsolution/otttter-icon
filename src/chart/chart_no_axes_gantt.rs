use crate::{Icon, Layer::*};

pub fn chart_no_axes_gantt() -> Icon {
    Icon::new(&[Line("M6 5h12"), Line("M4 12h10"), Line("M12 19h8")])
}
