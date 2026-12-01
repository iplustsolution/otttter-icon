use crate::{Icon, Layer::*};

pub fn r#move() -> Icon {
    Icon::new(&[
        Line("M12 2v20"),
        Line("m15 19-3 3-3-3"),
        Line("m19 9 3 3-3 3"),
        Line("M2 12h20"),
        Line("m5 9-3 3 3 3"),
        Line("m9 5 3-3 3 3"),
    ])
}
