use crate::{Icon, Layer::*};

pub fn chart_no_axes_column_decreasing() -> Icon {
    Icon::new(&[Line("M5 21V3"), Line("M12 21V9"), Line("M19 21v-6")])
}
