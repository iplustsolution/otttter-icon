use crate::{Icon, Layer::*};

pub fn wifi_sync() -> Icon {
    Icon::new(&[
        Line("M11.965 10.105v4L13.5 12.5a5 5 0 0 1 8 1.5"),
        Line("M11.965 14.105h4"),
        Line("M17.965 18.105h4L20.43 19.71a5 5 0 0 1-8-1.5"),
        Line("M2 8.82a15 15 0 0 1 20 0"),
        Line("M21.965 22.105v-4"),
        Line("M5 12.86a10 10 0 0 1 3-2.032"),
        Line("M8.5 16.429h.01"),
    ])
}
