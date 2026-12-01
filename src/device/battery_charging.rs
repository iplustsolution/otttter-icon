use crate::{Icon, Layer::*};

pub fn battery_charging() -> Icon {
    Icon::new(&[
        Line("m11 7-3 5h4l-3 5"),
        Line("M14.856 6H16a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-2.935"),
        Line("M22 14v-4"),
        Line("M5.14 18H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h2.936"),
    ])
}
