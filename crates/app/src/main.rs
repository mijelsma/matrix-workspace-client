use gpui_kit::{AppContext as _, Bounds, Point, WindowBounds, WindowOptions, px, size};
use matrix_workspace_client::{ComponentGallery, WorkspaceScreen, demo_presentation};

fn main() {
    let mode = RunMode::from_args();
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            match mode {
                RunMode::Gallery => {
                    gpui_kit::open_window(mode.window_options(), cx, |window, cx| {
                        cx.new(|cx| ComponentGallery::new(window, cx))
                    })
                    .expect("failed to open the component gallery");
                }
                RunMode::Workspace | RunMode::Narrow => {
                    gpui_kit::open_window(mode.window_options(), cx, |window, cx| {
                        cx.new(|cx| WorkspaceScreen::new(demo_presentation(), window, cx))
                    })
                    .expect("failed to open the workspace");
                }
            }
        });
}

#[derive(Clone, Copy)]
enum RunMode {
    Workspace,
    Narrow,
    Gallery,
}

impl RunMode {
    fn from_args() -> Self {
        if std::env::args().any(|argument| argument == "--gallery") {
            Self::Gallery
        } else if std::env::args().any(|argument| argument == "--narrow") {
            Self::Narrow
        } else {
            Self::Workspace
        }
    }

    fn window_options(self) -> WindowOptions {
        let viewport = match self {
            Self::Workspace => size(px(1180.), px(800.)),
            Self::Narrow => size(px(620.), px(780.)),
            Self::Gallery => size(px(1040.), px(820.)),
        };

        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: Point::default(),
                size: viewport,
            })),
            ..Default::default()
        }
    }
}
