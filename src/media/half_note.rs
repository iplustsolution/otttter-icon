use crate::{Icon, Layer::*};

pub fn half_note() -> Icon {
    Icon::new(&[
        Shadow("M8.64 23.1A3.36 0.6 0 1 1 15.36 23.1A3.36 0.6 0 1 1 8.64 23.1Z"),
        Body("M8 18a4 4 0 1 0 8 0a4 4 0 1 0 -8 0Z"),
        Highlight("M10.147 17.37A1.02 0.561 -40 1 1 11.71 16.059A1.02 0.561 -40 1 1 10.147 17.37Z"),
        Line("M8 18a4 4 0 1 0 8 0a4 4 0 1 0 -8 0Z"),
        Line("M16 18V2"),
    ])
}
