use crate::{Icon, Layer::*};

pub fn reply_all() -> Icon {
    Icon::new(&[
        Line("m12 17-5-5 5-5"),
        Line("M22 18v-2a4 4 0 0 0-4-4H7"),
        Line("m7 17-5-5 5-5"),
    ])
}
