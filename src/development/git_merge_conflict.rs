use crate::{Icon, Layer::*};

pub fn git_merge_conflict() -> Icon {
    Icon::new(&[
        Shadow("M15 22.3A3 0.6 0 1 1 21 22.3A3 0.6 0 1 1 15 22.3Z"),
        Body("M15 18a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Highlight(
            "M16.596 17.721A0.9 0.495 -40 1 1 17.975 16.564A0.9 0.495 -40 1 1 16.596 17.721Z",
        ),
        Line("M12 6h4a2 2 0 0 1 2 2v7"),
        Line("M6 12v9"),
        Line("m8.5 3.5-5 5"),
        Line("m8.5 8.5-5-5"),
        Line("M15 18a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
    ])
}
