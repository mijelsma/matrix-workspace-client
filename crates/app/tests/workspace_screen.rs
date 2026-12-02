use gpui_kit::{
    AppContext as _, Bounds, Point, TestAppContext, WindowBounds, WindowOptions, px, size,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use matrix_workspace_client::{ComponentGallery, WorkspaceScreen, demo_presentation};

#[gpui_kit::test]
fn renders_desktop_and_narrow_workspace_layouts(cx: &mut TestAppContext) {
    for (width, sidebar_count) in [(1180., 1), (620., 0)] {
        cx.update(gpui_kit::init);
        let (window, _) = cx.update(|cx| {
            gpui_kit::open_window(window_options(width, 780.), cx, |window, cx| {
                cx.new(|cx| WorkspaceScreen::new(demo_presentation(), window, cx))
            })
            .expect("workspace test window should open")
        });

        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find_all("conversation-sidebar").len(), sidebar_count);
            assert_eq!(window.find_all("message-composer").len(), 1);
            assert_eq!(
                window.find_all_by_label("Message #general").len(),
                1,
                "the real multiline composer should remain accessible",
            );

            if width == 1180. {
                let input_id = window
                    .find_by_label("Message #general")
                    .path()
                    .last()
                    .expect("the composer should have an observed input id")
                    .clone();
                window.click(input_id, cx);
                window.input("Hello 🌍", cx);
                let composer = window.find_by_label("Message #general");
                assert_eq!(composer.focused(), Some(true));
                assert_eq!(composer.value(), Some("Hello 🌍"));

                window.click(("room", 1usize), cx);
                window.render_frame(cx);
                assert_eq!(window.find_all_by_label("Message #product").len(), 1);
            }
        })
        .expect("workspace frame should render");
    }
}

#[gpui_kit::test]
fn renders_the_component_gallery(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (window, _) = cx.update(|cx| {
        gpui_kit::open_window(window_options(1040., 820.), cx, |window, cx| {
            cx.new(|cx| ComponentGallery::new(window, cx))
        })
        .expect("gallery test window should open")
    });

    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find_all("component-gallery").len(), 1);
        assert_eq!(window.find_all(("status-banner", 0usize)).len(), 1);
        assert_eq!(window.find_all(("status-banner", 1usize)).len(), 1);
        assert_eq!(window.find_all(("status-banner", 2usize)).len(), 1);
    })
    .expect("gallery frame should render");
}

fn window_options(width: f32, height: f32) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: Point::default(),
            size: size(px(width), px(height)),
        })),
        ..Default::default()
    }
}
