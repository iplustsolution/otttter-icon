use crate::{Icon, Layer::*};

pub fn clock_arrow_down() -> Icon {
    Icon::new(&[
        Line("M12 6v6l2.422 1.211"),
        Line("m18 21-3-3"),
        Line("m21 18-3 3v-6"),
        Line("M21.83 13.849a10 10 0 10-8.565 8.073"),
    ])
}
