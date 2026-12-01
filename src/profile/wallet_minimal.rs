use crate::{Icon, Layer::*};

pub fn wallet_minimal() -> Icon {
    Icon::new(&[
        Line("M17 14h.01"),
        Line("M7 7h12a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14"),
    ])
}
