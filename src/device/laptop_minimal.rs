use crate::{Icon, Layer::*};

pub fn laptop_minimal() -> Icon {
    Icon::new(&[
        Shadow("M4.5 21.3A7.5 0.6 0 1 1 19.5 21.3A7.5 0.6 0 1 1 4.5 21.3Z"),
        Body("M5 4h14a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-8a2 2 0 0 1 2 -2Z"),
        Highlight("M7.841 8.95A1.7 0.935 -40 1 1 10.445 6.764A1.7 0.935 -40 1 1 7.841 8.95Z"),
        Line("M5 4h14a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-8a2 2 0 0 1 2 -2Z"),
        Line("M2 20L22 20"),
    ])
}
