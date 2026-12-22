//! Scaled image icons (port of `FlatScaledImageIconTest`).

use super::prelude::*;

pub fn show(frame: &Rc<FlatTestFrame>) {
    frame.set_content(create);
}

fn create() -> Component {
    let panel = Component::panel(MigLayout::new("", "", ""));
    for name in [
        "test16.png",
        "test24.png",
        "test32.png",
        "test48.png",
        "animated-spinner16.gif",
        "animated-spinner24.gif",
        "animated-spinner32.gif",
        "animated-spinner48.gif",
    ] {
        let Some(image_icon) = image_icon(name) else { continue };
        let scaled: Rc<dyn Icon> = Rc::new(ScaledImageIcon::new(&image_icon));
        for (i, (c, icon)) in [
            (Component::label(""), image_icon.clone() as Rc<dyn Icon>),
            (Component::button(""), image_icon.clone()),
            (Component::label(""), scaled.clone()),
            (Component::button(""), scaled),
            (Component::button(""), Rc::new(ScaledImageIcon::new(&image_icon))),
        ]
        .into_iter()
        .enumerate()
        {
            c.set_icon(Some(icon));
            panel.add_to(c, if i == 0 { "newline" } else { "" });
        }
    }
    panel
}
