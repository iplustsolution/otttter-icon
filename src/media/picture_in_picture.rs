use crate::{Icon, Layer::*};

pub fn picture_in_picture() -> Icon {
    Icon::new(&[
        Shadow("M12.8 22.3A4.2 0.6 0 1 1 21.2 22.3A4.2 0.6 0 1 1 12.8 22.3Z"),
        Body("M13 14h8a1 1 0 0 1 1 1v5a1 1 0 0 1 -1 1h-8a1 1 0 0 1 -1 -1v-5a1 1 0 0 1 1 -1Z"),
        Highlight("M14.882 17.007A0.9 0.495 -40 1 1 16.261 15.85A0.9 0.495 -40 1 1 14.882 17.007Z"),
        Line("M2 10h6V4"),
        Line("m2 4 6 6"),
        Line("M21 10V7a2 2 0 0 0-2-2h-7"),
        Line("M3 14v2a2 2 0 0 0 2 2h3"),
        Line("M13 14h8a1 1 0 0 1 1 1v5a1 1 0 0 1 -1 1h-8a1 1 0 0 1 -1 -1v-5a1 1 0 0 1 1 -1Z"),
    ])
}
