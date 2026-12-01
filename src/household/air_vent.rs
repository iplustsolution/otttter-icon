use crate::{Icon, Layer::*};

pub fn air_vent() -> Icon {
    Icon::new(&[
        Line("M18 17.5a2.5 2.5 0 1 1-4 2.03V12"),
        Line("M6 12H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"),
        Line("M6 8h12"),
        Line("M6.6 15.572A2 2 0 1 0 10 17v-5"),
    ])
}
