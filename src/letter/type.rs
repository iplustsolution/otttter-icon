use crate::{Icon, Layer::*};

pub fn r#type() -> Icon {
    Icon::new(&[
        Line("M12 4v16"),
        Line("M4 7V5a1 1 0 0 1 1-1h14a1 1 0 0 1 1 1v2"),
        Line("M9 20h6"),
    ])
}
