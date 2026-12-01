use crate::{Icon, Layer::*};

pub fn gallery_horizontal() -> Icon {
    Icon::new(&[
        Shadow("M6.96 22.3A5.04 0.6 0 1 1 17.04 22.3A5.04 0.6 0 1 1 6.96 22.3Z"),
        Body("M8 3h8a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-8a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Highlight("M8.912 9.664A1.7 0.935 -40 1 1 11.517 7.479A1.7 0.935 -40 1 1 8.912 9.664Z"),
        Line("M2 3v18"),
        Line("M8 3h8a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-8a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Line("M22 3v18"),
    ])
}
