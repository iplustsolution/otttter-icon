use crate::{Icon, Layer::*};

pub fn plug_2() -> Icon {
    Icon::new(&[
        Shadow("M6.96 23.1A5.04 0.6 0 1 1 17.04 23.1A5.04 0.6 0 1 1 6.96 23.1Z"),
        Body("M6 11V8h12v3a6 6 0 1 1-12 0Z"),
        Highlight(
            "M9.303 11.765A1.19 0.655 -40 1 1 11.126 10.235A1.19 0.655 -40 1 1 9.303 11.765Z",
        ),
        Line("M9 2v6"),
        Line("M15 2v6"),
        Line("M12 17v5"),
        Line("M5 8h14"),
        Line("M6 11V8h12v3a6 6 0 1 1-12 0Z"),
    ])
}
