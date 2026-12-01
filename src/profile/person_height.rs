use crate::{Icon, Layer::*};

pub fn person_height() -> Icon {
    Icon::new(&[
        Line("m11 21-.578-1.734A26.6 26.6 0 008 14a26.6 26.6 0 00-2.422 5.266L5 21"),
        Line("M21 12h-4"),
        Line("M21 16h-2"),
        Line("M21 20h-4"),
        Line("M21 4h-4"),
        Line("M21 8h-2"),
        Line("M3 13s2.415-5 5-5 5 5 5 5"),
        Line("M8 8v6"),
        Line("M7 4a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
    ])
}
