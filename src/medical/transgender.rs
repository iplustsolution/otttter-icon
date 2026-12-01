use crate::{Icon, Layer::*};

pub fn transgender() -> Icon {
    Icon::new(&[
        Shadow("M8.64 23.1A3.36 0.6 0 1 1 15.36 23.1A3.36 0.6 0 1 1 8.64 23.1Z"),
        Body("M8 12a4 4 0 1 0 8 0a4 4 0 1 0 -8 0Z"),
        Highlight("M10.147 11.37A1.02 0.561 -40 1 1 11.71 10.059A1.02 0.561 -40 1 1 10.147 11.37Z"),
        Line("M12 16v6"),
        Line("M14 20h-4"),
        Line("M18 2h4v4"),
        Line("m2 2 7.17 7.17"),
        Line("M2 5.355V2h3.357"),
        Line("m22 2-7.17 7.17"),
        Line("M8 5 5 8"),
        Line("M8 12a4 4 0 1 0 8 0a4 4 0 1 0 -8 0Z"),
    ])
}
