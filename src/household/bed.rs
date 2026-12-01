use crate::{Icon, Layer::*};

pub fn bed() -> Icon {
    Icon::new(&[
        Shadow("M4.5 21.3A7.5 0.6 0 1 1 19.5 21.3A7.5 0.6 0 1 1 4.5 21.3Z"),
        Body("M6 13.75L6 16L5 17L3 17L2 16L2 11.25L2 9L3 8L5 8L6 9Z"),
        Body("M7 8L20.625 8.125L22 9.625L22 16L21 17L7 17L6 16L6 9Z"),
        Highlight(
            "M10.588 11.765A1.19 0.655 -40 1 1 12.412 10.235A1.19 0.655 -40 1 1 10.588 11.765Z",
        ),
        Line("M2 4v16"),
        Line("M2 8h18a2 2 0 0 1 2 2v10"),
        Line("M2 17h20"),
        Line("M6 8v9"),
    ])
}
