use crate::{Icon, Layer::*};

pub fn laptop_minimal_check() -> Icon {
    Icon::new(&[
        Shadow("M4.5 21.3A7.5 0.6 0 1 1 19.5 21.3A7.5 0.6 0 1 1 4.5 21.3Z"),
        Body("M5 4h14a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-8a2 2 0 0 1 2 -2Z"),
        Highlight("M7.841 8.593A1.7 0.935 -40 1 1 10.445 6.407A1.7 0.935 -40 1 1 7.841 8.593Z"),
        Line("M2 20h20"),
        Line("m9 10 2 2 4-4"),
        Line("M5 4h14a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-8a2 2 0 0 1 2 -2Z"),
    ])
}
