use crate::{Icon, Layer::*};

pub fn person() -> Icon {
    Icon::new(&[
        Line("M12 8v6"),
        Line("m15 21-.578-1.734A26.6 26.6 0 0012 14a26.6 26.6 0 00-2.422 5.266L9 21"),
        Line("M7 13s2.415-5 5-5 5 5 5 5"),
        Line("M11 4a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
    ])
}
