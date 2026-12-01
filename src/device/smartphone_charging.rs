use crate::{Icon, Layer::*};

pub fn smartphone_charging() -> Icon {
    Icon::new(&[
        Shadow("M6.96 23.1A5.04 0.6 0 1 1 17.04 23.1A5.04 0.6 0 1 1 6.96 23.1Z"),
        Body("M8 2h8a2 2 0 0 1 2 2v16a2 2 0 0 1 -2 2h-8a2 2 0 0 1 -2 -2v-16a2 2 0 0 1 2 -2Z"),
        Highlight("M8.198 9.236A1.7 0.935 -40 1 1 10.802 7.05A1.7 0.935 -40 1 1 8.198 9.236Z"),
        Line("M12.667 8 10 12h4l-2.667 4"),
        Line("M8 2h8a2 2 0 0 1 2 2v16a2 2 0 0 1 -2 2h-8a2 2 0 0 1 -2 -2v-16a2 2 0 0 1 2 -2Z"),
    ])
}
