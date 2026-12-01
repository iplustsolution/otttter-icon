use crate::{Icon, Layer::*};

pub fn battery_plus() -> Icon {
    Icon::new(&[
        Line("M10 9v6"),
        Line("M12.543 6H16a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-3.605"),
        Line("M22 14v-4"),
        Line("M7 12h6"),
        Line("M7.606 18H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h3.606"),
    ])
}
