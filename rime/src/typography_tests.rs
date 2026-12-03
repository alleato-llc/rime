use super::*;

#[test]
fn nothing_entered_names_no_font() {
    assert_eq!(fonts(), Fonts::default());
}

#[test]
fn entered_fonts_last_while_the_scope_does_and_a_heading_falls_back_to_the_body() {
    let menlo = Font::with_name("Menlo");
    {
        let _scope = enter(Fonts {
            body: Some(menlo),
            heading: None,
        });
        assert_eq!(fonts().body, Some(menlo));
        assert_eq!(fonts().heading(), Some(menlo));
        let serif = Font::with_name("Georgia");
        let _inner = enter(Fonts {
            body: Some(menlo),
            heading: Some(serif),
        });
        assert_eq!(fonts().heading(), Some(serif));
    }
    assert_eq!(fonts(), Fonts::default());
}

#[test]
fn text_and_headings_are_drawn_in_the_fonts_entered() {
    use crate::testing::render;
    use iced::{Element, Size, Theme};
    let size = Size::new(240.0, 40.0);
    let draw = |fonts: Fonts, as_heading: bool| {
        let _scope = enter(fonts);
        let line = if as_heading {
            heading("Kind of Blue")
        } else {
            text("Kind of Blue")
        };
        let view: Element<'_, ()> = line.size(20).into();
        render(view, &Theme::Light, size).pixels
    };
    let mono = Font::MONOSPACE;
    let plain = draw(Fonts::default(), false);
    assert_ne!(
        draw(
            Fonts {
                body: Some(mono),
                heading: None
            },
            false
        ),
        plain,
        "the body font is drawn"
    );
    // A heading font changes headings, not the body's text.
    let headed = Fonts {
        body: None,
        heading: Some(mono),
    };
    assert_eq!(draw(headed, false), plain);
    assert_ne!(draw(headed, true), plain);
}
