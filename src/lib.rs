mod color;
mod icon;

pub mod action;
pub mod brand;
pub mod communication;
pub mod love;
pub mod media;
pub mod money;
pub mod navigation;
pub mod place;
pub mod profile;
pub mod security;
pub mod status;
pub mod time;
pub mod tool;

pub use action::*;
pub use brand::*;
pub use communication::*;
pub use icon::{Icon, Layer};
pub use love::*;
pub use media::*;
pub use money::*;
pub use navigation::*;
pub use place::*;
pub use profile::*;
pub use security::*;
pub use status::*;
pub use time::*;
pub use tool::*;

pub type Make = fn() -> Icon;

pub const ICONS: &[(&str, Make)] = &[
    ("plus", plus),
    ("check", check),
    ("tick", tick),
    ("check_circle", check_circle),
    ("close", close),
    ("cross", cross),
    ("download", download),
    ("refresh", refresh),
    ("rewind", rewind),
    ("share", share),
    ("apple", apple),
    ("google_play", google_play),
    ("chat", chat),
    ("mail", mail),
    ("bell", bell),
    ("send", send),
    ("paper_plane", paper_plane),
    ("heart", heart),
    ("heart_filled", heart_filled),
    ("heart_crack", heart_crack),
    ("camera", camera),
    ("image", image),
    ("video", video),
    ("play", play),
    ("pause", pause),
    ("coin", coin),
    ("coin_filled", coin_filled),
    ("crown", crown),
    ("gift", gift),
    ("back", back),
    ("chevron_right", chevron_right),
    ("chevron_down", chevron_down),
    ("arrow_right", arrow_right),
    ("menu", menu),
    ("more", more),
    ("logout", logout),
    ("compass", compass),
    ("globe", globe),
    ("pin", pin),
    ("user", user),
    ("users", users),
    ("lock", lock),
    ("shield", shield),
    ("block", block),
    ("key", key),
    ("eye", eye),
    ("eye_off", eye_off),
    ("verified", verified),
    ("alert", alert),
    ("info", info),
    ("help", help),
    ("flag", flag),
    ("star", star),
    ("sparkle", sparkle),
    ("smile", smile),
    ("clock", clock),
    ("infinity", infinity),
    ("settings", settings),
    ("search", search),
    ("filter", filter),
    ("edit", edit),
    ("trash", trash),
    ("bin", bin),
    ("link", link),
];

pub fn named(name: &str) -> Option<Icon> {
    let wanted = simple(name);
    ICONS.iter().find(|(known, _)| simple(known) == wanted).map(|(_, make)| make())
}

fn simple(name: &str) -> String {
    name.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect()
}
