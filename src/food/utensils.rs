use crate::{Icon, Layer::*};

pub fn utensils() -> Icon {
    Icon::new(&[
        Shadow("M15.5 23.1A3 0.6 0 1 1 21.5 23.1A3 0.6 0 1 1 15.5 23.1Z"),
        Body("M21 15L21 2A5 5 0 0 0 16 7L16 13C16 14.1 16.9 15 18 15L21 15Z"),
        Highlight("M17.382 6.811A0.9 0.495 -40 1 1 18.761 5.654A0.9 0.495 -40 1 1 17.382 6.811Z"),
        Line("M3 2v7c0 1.1.9 2 2 2h4a2 2 0 0 0 2-2V2"),
        Line("M7 2v20"),
        Line("M21 15V2a5 5 0 0 0-5 5v6c0 1.1.9 2 2 2h3Zm0 0v7"),
    ])
}
