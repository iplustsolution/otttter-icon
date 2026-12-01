use crate::{Icon, Layer::*};

pub fn clock_arrow_right() -> Icon {
    Icon::new(&[
        Line("M12 6v6l2.422 1.211"),
        Line("M13.85 21.83a10 10 0 118.07-8.566"),
        Line("m18 15 3 3-3 3"),
        Line("M21 18h-6"),
    ])
}
