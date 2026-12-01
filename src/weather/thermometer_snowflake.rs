use crate::{Icon, Layer::*};

pub fn thermometer_snowflake() -> Icon {
    Icon::new(&[
        Shadow("M14.64 23.1A3.36 0.6 0 1 1 21.36 23.1A3.36 0.6 0 1 1 14.64 23.1Z"),
        Body("M20 14.54a4 4 0 1 1-4 0V4a2 2 0 0 1 4 0z"),
        Highlight("M17.31 8.542A0.621 0.341 -40 1 1 18.261 7.744A0.621 0.341 -40 1 1 17.31 8.542Z"),
        Line("m10 20-1.25-2.5L6 18"),
        Line("M10 4 8.75 6.5 6 6"),
        Line("M10.585 15H10"),
        Line("M2 12h6.5L10 9"),
        Line("M20 14.54a4 4 0 1 1-4 0V4a2 2 0 0 1 4 0z"),
        Line("m4 10 1.5 2L4 14"),
        Line("m7 21 3-6-1.5-3"),
        Line("m7 3 3 6h2"),
    ])
}
