use gpui_kit::{
    AppContext as _, Bounds, Point, TestAppContext, WindowBounds, WindowOptions, px, size,
    test::TestWindowExt as _,
};
use matrix_workspace_client::{WorkspaceScreen, demo_workspace};

#[gpui_kit::test]
fn renders_the_workspace_and_virtual_timeline(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (window, _) = cx.update(|cx| {
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: Point::default(),
                    size: size(px(1024.), px(720.)),
                })),
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|_| WorkspaceScreen::new(demo_workspace())),
        )
        .expect("workspace test window should open")
    });

    cx.update_window(window, |_, window, cx| window.render_frame(cx))
        .expect("workspace frame should render");
}
