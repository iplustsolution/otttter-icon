use crate::{Icon, Layer::*};

pub fn door_closed_package() -> Icon {
    Icon::new(&[
        Shadow("M14.64 22.3A3.36 0.6 0 1 1 21.36 22.3A3.36 0.6 0 1 1 14.64 22.3Z"),
        Body("M15 13h6a1 1 0 0 1 1 1v6a1 1 0 0 1 -1 1h-6a1 1 0 0 1 -1 -1v-6a1 1 0 0 1 1 -1Z"),
        Highlight(
            "M17.861 18.299A1.02 0.561 -40 1 1 19.424 16.987A1.02 0.561 -40 1 1 17.861 18.299Z",
        ),
        Line("M18 13v3"),
        Line("M19 9V5a2 2 0 00-2-2H7a2 2 0 00-2 2v16"),
        Line("M2 21h8"),
        Line("M9 12h.01"),
        Line("M15 13h6a1 1 0 0 1 1 1v6a1 1 0 0 1 -1 1h-6a1 1 0 0 1 -1 -1v-6a1 1 0 0 1 1 -1Z"),
    ])
}
