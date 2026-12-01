use crate::{Icon, Layer::*};

pub fn memory_stick() -> Icon {
    Icon::new(&[
        Shadow("M4.5 19.3A7.5 0.6 0 1 1 19.5 19.3A7.5 0.6 0 1 1 4.5 19.3Z"),
        Body("M4 6h16a2 2 0 0 1 2 2v6a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-6a2 2 0 0 1 2 -2Z"),
        Highlight("M5.172 9.588A1.36 0.748 -40 1 1 7.256 7.84A1.36 0.748 -40 1 1 5.172 9.588Z"),
        Line("M12 12v-2"),
        Line("M12 18v-2"),
        Line("M16 12v-2"),
        Line("M16 18v-2"),
        Line("M2 11h1.5"),
        Line("M20 18v-2"),
        Line("M20.5 11H22"),
        Line("M4 18v-2"),
        Line("M8 12v-2"),
        Line("M8 18v-2"),
        Line("M4 6h16a2 2 0 0 1 2 2v6a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-6a2 2 0 0 1 2 -2Z"),
    ])
}
