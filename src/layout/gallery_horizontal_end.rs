use crate::{Icon, Layer::*};

pub fn gallery_horizontal_end() -> Icon {
    Icon::new(&[
        Shadow("M10.96 22.3A5.04 0.6 0 1 1 21.04 22.3A5.04 0.6 0 1 1 10.96 22.3Z"),
        Body("M12 3h8a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-8a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Highlight("M12.912 9.664A1.7 0.935 -40 1 1 15.517 7.479A1.7 0.935 -40 1 1 12.912 9.664Z"),
        Line("M2 7v10"),
        Line("M6 5v14"),
        Line("M12 3h8a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-8a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
    ])
}
