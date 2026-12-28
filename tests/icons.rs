use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use otttter_icon::*;

#[test]
fn every_icon_renders_an_svg() {
    for (name, make) in ICONS {
        let svg = make().to_string();
        assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\"") && svg.ends_with("</svg>") && svg.contains("viewBox="), "{name}: {svg}");
        assert!(svg.contains("<path"), "{name} draws nothing");
    }
}

#[test]
fn every_icon_file_is_listed_once() {
    let names: BTreeSet<&str> = ICONS.iter().map(|(name, _)| *name).collect();
    assert_eq!(names.len(), ICONS.len(), "a name is listed twice");
    let mut files = BTreeSet::new();
    for folder in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src")).unwrap().flatten().filter(|entry| entry.path().is_dir()) {
        for file in fs::read_dir(folder.path()).unwrap().flatten() {
            let stem = file.path().file_stem().unwrap().to_string_lossy().into_owned();
            if stem != "mod" {
                files.insert(stem);
            }
        }
    }
    let listed: BTreeSet<String> = names.iter().map(|name| name.to_string()).collect();
    assert_eq!(files, listed);
}

#[test]
fn finds_an_icon_by_any_spelling_of_its_name() {
    assert_eq!(named("heart_filled"), Some(heart_filled()));
    assert_eq!(named("heartFilled"), Some(heart_filled()));
    assert_eq!(named("Eye-Off"), Some(eye_off()));
    assert_eq!(named("nothing"), None);
}

#[test]
fn an_unknown_name_says_what_was_probably_meant() {
    assert_eq!(try_named("heart"), Ok(heart()));
    let typo = try_named("hart").expect_err("not an icon");
    assert_eq!(typo.name(), "hart");
    assert!(typo.suggestions().contains(&"heart") && typo.suggestions().len() <= 3, "{typo}");
    assert!(typo.to_string().starts_with("there is no icon named \"hart\". Did you mean \""), "{typo}");
    let meaning = try_named("vitals").expect_err("not an icon");
    assert!(meaning.suggestions().contains(&"activity"), "{meaning}");
    let hopeless = try_named("qqqqqqqqqqqqqq").expect_err("not an icon");
    assert!(hopeless.suggestions().is_empty() && hopeless.to_string().contains("https://otttter.com/package/otttter-icon"), "{hopeless}");
    assert!(try_named("").is_err_and(|error| error.suggestions().is_empty()));
    assert!(try_named(&"é".repeat(100_000)).is_err_and(|error| error.name().chars().count() == 40));
}

#[test]
fn motion_only_runs_for_people_who_allow_it() {
    assert!(loader().spin().to_string().contains(" class=\"motion-safe:animate-spin\""));
    assert!(heart().pulse().class("size-6").to_string().contains(" class=\"size-6 motion-safe:animate-pulse\""));
    assert!(!heart().to_string().contains("animate"));
    for (name, make) in ICONS {
        let svg = make().to_string();
        assert!(!svg.contains("<animate") && !svg.contains("<style"), "{name} moves on its own");
    }
}

#[test]
fn an_icon_is_hidden_unless_its_title_says_something() {
    let quiet = heart().title(" ").to_string();
    assert!(quiet.contains("aria-hidden=\"true\"") && !quiet.contains("role=\"img\"") && !quiet.contains("<title>"), "{quiet}");
    let loud = heart().title("Liked").to_string();
    assert!(loud.contains("role=\"img\" aria-label=\"Liked\"") && loud.contains("<title>Liked</title>") && !loud.contains("aria-hidden"), "{loud}");
}

#[test]
fn a_flat_icon_needs_no_gradient() {
    for (name, make) in ICONS {
        let svg = make().flat().fill("#ff0000").to_string();
        assert!(!svg.contains("Gradient") && !svg.contains("url("), "{name}: {svg}");
    }
}

#[test]
fn finds_an_icon_by_its_old_lucide_name() {
    assert_eq!(named("home"), Some(house()));
    assert_eq!(named("alert-triangle"), named("triangle_exclamation_point"));
    for (old, new) in ALIASES {
        assert!(named(new).is_some(), "{old} points at {new}, which is missing");
        assert!(!ICONS.iter().any(|(name, _)| name == old), "{old} is an icon and an alias");
    }
}

#[test]
fn the_catalog_lists_every_icon_once_with_its_folder() {
    let listed: BTreeSet<&str> = ICONS.iter().map(|(name, _)| *name).collect();
    let cataloged: BTreeSet<&str> = CATALOG.iter().map(|(name, _, _)| *name).collect();
    assert_eq!(cataloged.len(), CATALOG.len(), "a name is in the catalog twice");
    assert_eq!(listed, cataloged);
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for (name, folder, _) in CATALOG {
        assert!(src.join(folder).join(format!("{name}.rs")).is_file(), "{name} is not in {folder}");
    }
    let tags = |wanted: &str| CATALOG.iter().find(|(name, _, _)| *name == wanted).map(|(_, _, tags)| *tags).unwrap_or_default();
    assert!(tags("heart").contains("love") && tags("house").contains("home"));
}

#[test]
fn rust_words_are_icons_too() {
    assert_eq!(named("box"), Some(r#box()));
    assert_eq!(named("move"), Some(r#move()));
    assert_eq!(named("type"), Some(r#type()));
}

#[test]
fn objects_get_depth_and_flat_keeps_the_outline() {
    for icon in [house(), calendar(), briefcase(), archive(), cloud(), laptop()] {
        let svg = icon.clone().to_string();
        assert!(svg.contains("linearGradient") && svg.contains("radialGradient"), "{svg}");
        let flat = icon.flat().to_string();
        assert!(!flat.contains("Gradient") && !flat.contains("fill-opacity=\"0.16\""), "{flat}");
    }
    assert!(ICONS.len() > 2200);
}

#[test]
fn defaults_follow_the_text_color_in_3d() {
    let svg = heart().to_string();
    assert!(svg.contains("width=\"24\"") && svg.contains("height=\"24\""), "{svg}");
    assert!(svg.contains("stroke=\"currentColor\"") && svg.contains("stop-color=\"currentColor\""), "{svg}");
    assert!(svg.contains("linearGradient") && svg.contains("radialGradient"), "{svg}");
    assert!(svg.contains("aria-hidden=\"true\"") && !svg.contains("role="), "{svg}");
}

#[test]
fn flat_keeps_only_the_drawing() {
    let svg = coin().color("#E3141C").flat().to_string();
    assert!(!svg.contains("Gradient") && !svg.contains("fill-opacity=\"0.16\""), "{svg}");
    assert!(svg.contains("stroke=\"#e3141c\""), "{svg}");
    let filled = heart().flat().fill("#ffd1d3").to_string();
    assert!(filled.contains("fill=\"#ffd1d3\""), "{filled}");
    assert!(!heart().flat().to_string().contains("fill=\"#"), "a flat outline has no body unless one is asked for");
    let solid = video().flat().color("#2b59ff").fill("#c9d6ff").to_string();
    assert!(solid.contains("fill=\"#2b59ff\""), "the play mark keeps the main color under a pale body: {solid}");
}

#[test]
fn small_icons_drop_the_depth_details() {
    let svg = heart().size(16).to_string();
    assert!(!svg.contains("radialGradient"), "{svg}");
}

#[test]
fn every_option_reaches_the_svg() {
    let svg = shield()
        .size(48)
        .color("rgb(10, 20, 30)")
        .stroke("#fff")
        .stroke_width(3.0)
        .fill("white")
        .accent("#00ff00")
        .highlight("#123456")
        .shadow("#654321")
        .background("#ffeeee")
        .radius(0.5)
        .padding(0.5)
        .class("shadow-lg")
        .title("Safe <ok>")
        .to_string();
    for wanted in ["width=\"48\"", "stroke=\"#ffffff\"", "stroke-width=\"3\"", "stop-color=\"#ffffff\"", "stop-color=\"#123456\"", "fill=\"#ffeeee\"", "rx=\"24\"", "viewBox=\"-12 -12 48 48\"", "class=\"shadow-lg\"", "role=\"img\"", "aria-label=\"Safe &lt;ok&gt;\"", "<title>Safe &lt;ok&gt;</title>"] {
        assert!(svg.contains(wanted), "missing {wanted} in {svg}");
    }
    assert!(!svg.contains("aria-hidden"), "{svg}");
    assert!(coin().shadow("#654321").size(32).to_string().contains("fill=\"#654321\""));
    assert!(coin_filled().accent("#00ff00").size(32).to_string().contains("stroke=\"#00ff00\""));
}

#[test]
fn a_background_gets_room_around_the_icon() {
    let svg = star().background("#000").to_string();
    assert!(svg.contains("viewBox=\"-6 -6 36 36\"") && svg.contains("<rect"), "{svg}");
    assert!(!star().to_string().contains("<rect"));
}

#[test]
fn two_different_icons_never_share_a_gradient() {
    let id = |svg: String| svg.split("id=\"").nth(1).map(|rest| rest.split('"').next().unwrap_or_default().to_string()).unwrap_or_default();
    assert_eq!(id(heart().to_string()), id(heart().to_string()));
    assert_ne!(id(heart().to_string()), id(heart().color("#E3141C").to_string()));
    assert_ne!(id(heart().to_string()), id(star().to_string()));
}

#[test]
fn brand_marks_keep_their_own_colors() {
    let svg = google_play().color("#000").to_string();
    for color in ["#EA4335", "#FBBC04", "#34A853", "#4285F4"] {
        assert!(svg.contains(color), "{color}");
    }
    assert!(svg.contains("viewBox=\"0 0 24 24\""));
}

#[test]
fn brand_logos_come_with_their_colors() {
    for name in ["facebook", "instagram", "x_logo", "youtube", "tiktok", "whatsapp", "discord", "pinterest", "threads", "telegram"] {
        assert!(named(name).is_some(), "{name} is missing");
        assert!(brand_color(name).is_some_and(|color| color.starts_with('#') && color.len() == 7), "{name} has no color");
    }
    assert_eq!(named("twitter"), Some(x_logo()));
    assert_eq!(named("devdotto"), Some(dev_to()));
    assert_eq!(brand_color("GitHub"), Some("#181717"));
    assert_eq!(brand_color("twitter"), brand_color("x_logo"));
    assert_eq!(brand_color("heart"), None);
    let svg = youtube().color(brand_color("youtube").unwrap()).to_string();
    assert!(svg.contains("fill=\"#ff0000\""), "{svg}");
    for (name, color) in BRAND_COLORS {
        assert!(named(name).is_some(), "{name} has a color but no icon");
        assert!(color.starts_with('#'), "{name}: {color}");
    }
    for (name, folder, tags) in CATALOG.iter().filter(|(_, folder, _)| *folder == "brand") {
        assert!(named(name).unwrap().to_string().contains("viewBox=\"0 0 24 24\""), "{name} is not on the 24 grid");
        assert!(tags.contains("brand logo"), "{name} in {folder}: {tags}");
    }
}

#[test]
fn every_name_finds_its_own_icon() {
    for (name, make) in ICONS {
        assert_eq!(named(name), Some(make()), "{name} finds another icon");
    }
    assert_eq!(named("letters"), Some(letters()));
    assert_eq!(named("letter_s"), Some(letter_s()));
}

#[test]
fn the_otter_family_is_complete() {
    let otters: Vec<&str> = CATALOG.iter().filter(|(_, folder, _)| *folder == "otter").map(|(name, _, _)| *name).collect();
    assert!(otters.len() >= 30, "{otters:?}");
    for name in otters {
        let svg = named(name).unwrap().to_string();
        assert!(svg.contains("viewBox=\"0 0 24 24\""), "{name}: {svg}");
    }
    let logo = otttter().color("#000").flat().to_string();
    assert!(logo.contains("#F7861E") && logo.contains("#8A4B2A"), "{logo}");
    assert_eq!(named("otter-face"), Some(otter_face()));
    assert_eq!(brand_color("otttter"), Some("#F7861E"));
}

#[test]
fn anyone_can_draw_their_own_icon() {
    let drop = Icon::new(&[
        Layer::Body("M12 3c4 5 6 8 6 11a6 6 0 0 1-12 0c0-3 2-6 6-11Z"),
        Layer::Highlight("M9 13a1.4 0.8 -50 1 1 2 -2a1.4 0.8 -50 1 1 -2 2Z"),
        Layer::Line("M12 3c4 5 6 8 6 11a6 6 0 0 1-12 0c0-3 2-6 6-11Z"),
    ]);
    let svg = drop.size(32).color("#2b59ff").to_string();
    assert!(svg.contains("stroke=\"#2b59ff\"") && svg.contains("radialGradient"), "{svg}");
    assert!(Icon::framed(48.0, 48.0, &[Layer::Dot("M0 0h48v48H0Z")]).to_string().contains("viewBox=\"0 0 48 48\""));
}

#[test]
fn every_tag_that_opens_also_closes() {
    for (name, make) in ICONS {
        let svg = make().title("x").background("#000").size(48).to_string();
        let opened = svg.matches('<').count();
        let closed = svg.matches("/>").count() + svg.matches("</").count() * 2;
        assert_eq!(opened, closed, "{name}: {svg}");
    }
}
