use crate::{Icon, Layer::*};

pub fn git_pull_request_create() -> Icon {
    Icon::new(&[
        Shadow("M3 22.3A3 0.6 0 1 1 9 22.3A3 0.6 0 1 1 3 22.3Z"),
        Body("M3 6a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Highlight("M4.596 5.721A0.9 0.495 -40 1 1 5.975 4.564A0.9 0.495 -40 1 1 4.596 5.721Z"),
        Line("M3 6a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Line("M6 9v12"),
        Line("M13 6h3a2 2 0 0 1 2 2v3"),
        Line("M18 15v6"),
        Line("M21 18h-6"),
    ])
}
