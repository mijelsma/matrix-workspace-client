use gpui_kit::{AppContext as _, WindowOptions};
use matrix_workspace_client::{WorkspaceScreen, demo_workspace};

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| WorkspaceScreen::new(demo_workspace()))
            })
            .expect("failed to open the application window");
        });
}
