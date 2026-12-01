use crate::{Icon, Layer::*};

pub fn link_interlocked() -> Icon {
    Icon::new(&[
        Line("M10 13a5 5 0 007.54.54l2-2a5 5 0 00-7.07-7.07l-.72.71"),
        Line("M14 11a5 5 0 00-7.54-.54l-2 2a5 5 0 007.07 7.07l.71-.71"),
    ])
}
