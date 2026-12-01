use crate::{Icon, Layer::*};

pub fn arrow_down_0_1() -> Icon {
    Icon::new(&[
        Shadow("M14 21.3A3 0.6 0 1 1 20 21.3A3 0.6 0 1 1 14 21.3Z"),
        Body("M17 4h0a2 2 0 0 1 2 2v2a2 2 0 0 1 -2 2h0a2 2 0 0 1 -2 -2v-2a2 2 0 0 1 2 -2Z"),
        Highlight(
            "M16.319 6.594A0.702 0.386 -40 1 1 17.395 5.692A0.702 0.386 -40 1 1 16.319 6.594Z",
        ),
        Line("m3 16 4 4 4-4"),
        Line("M7 20V4"),
        Line("M17 4h0a2 2 0 0 1 2 2v2a2 2 0 0 1 -2 2h0a2 2 0 0 1 -2 -2v-2a2 2 0 0 1 2 -2Z"),
        Line("M17 20v-6h-2"),
        Line("M15 20h4"),
    ])
}
