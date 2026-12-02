#![cfg_attr(target_family = "wasm", no_main)]

#[cfg_attr(target_family = "wasm", path = "browser_appearance_store.rs")]
#[cfg_attr(not(target_family = "wasm"), path = "native_appearance_store.rs")]
mod appearance_store;
#[cfg(any(test, target_family = "wasm"))]
mod web_assets;

#[cfg(target_family = "wasm")]
use std::borrow::Cow;
use std::rc::Rc;

use gpui_kit::{AppContext as _, WindowOptions};
#[cfg(not(target_family = "wasm"))]
use gpui_kit::{Bounds, Point, WindowBounds, px, size};
#[cfg(not(target_family = "wasm"))]
use matrix_workspace_client::ComponentGallery;
use matrix_workspace_client::{AccountSessionServices, WorkspaceScreen, demo_presentation};
use matrix_workspace_matrix::{MatrixAccountSession, MatrixHomeserverDiscovery};

use crate::appearance_store::AppearanceStore;

#[cfg(target_family = "wasm")]
const NOTO_SANS_CJK_REGULAR: &[u8] = include_bytes!("../assets/fonts/NotoSansCJK-Regular.ttc");
#[cfg(target_family = "wasm")]
const _: () = assert!(
    NOTO_SANS_CJK_REGULAR.len() == 19_484_784
        && NOTO_SANS_CJK_REGULAR[0] == b't'
        && NOTO_SANS_CJK_REGULAR[1] == b't'
        && NOTO_SANS_CJK_REGULAR[2] == b'c'
        && NOTO_SANS_CJK_REGULAR[3] == b'f'
);

#[cfg(not(target_family = "wasm"))]
fn main() {
    run(RunMode::from_args());
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    gpui_kit::platform::web_init();
    run(RunMode::Workspace);
}

fn run(mode: RunMode) {
    gpui_kit::application()
        .with_assets(assets())
        .run(move |cx| {
            #[cfg(target_family = "wasm")]
            load_web_fonts(cx);
            gpui_kit::init(cx);
            #[cfg(target_family = "wasm")]
            gpui_kit::component::Theme::update(cx, |theme| {
                theme.font_family = "Ubuntu".into();
                theme.mono_font_family = "Hack".into();
            });
            match mode {
                #[cfg(not(target_family = "wasm"))]
                RunMode::Gallery | RunMode::GalleryNarrow => {
                    gpui_kit::open_window(mode.window_options(), cx, |window, cx| {
                        cx.new(|cx| ComponentGallery::new(window, cx))
                    })
                    .expect("failed to open the component gallery");
                }
                _ => {
                    let account_session = Rc::new(MatrixAccountSession::default());
                    let appearance_store = Rc::new(AppearanceStore::new(cx));
                    gpui_kit::open_window(mode.window_options(), cx, |window, cx| {
                        cx.new(|cx| {
                            WorkspaceScreen::new(
                                demo_presentation(),
                                Rc::new(MatrixHomeserverDiscovery),
                                AccountSessionServices::new(
                                    account_session.clone(),
                                    account_session.clone(),
                                    account_session.clone(),
                                    account_session,
                                ),
                                appearance_store,
                                window,
                                cx,
                            )
                        })
                    })
                    .expect("failed to open the workspace");
                }
            }
            cx.activate(true);
        });
}

#[cfg(target_family = "wasm")]
fn load_web_fonts(cx: &gpui_kit::App) {
    cx.text_system()
        .add_fonts(web_fonts())
        .expect("failed to load browser fonts");
}

#[cfg(target_family = "wasm")]
fn web_fonts() -> Vec<Cow<'static, [u8]>> {
    vec![
        Cow::Borrowed(epaint_default_fonts::UBUNTU_LIGHT),
        Cow::Borrowed(epaint_default_fonts::HACK_REGULAR),
        Cow::Borrowed(NOTO_SANS_CJK_REGULAR),
    ]
}

#[cfg(not(target_family = "wasm"))]
fn assets() -> gpui_kit::assets::Assets {
    gpui_kit::assets::Assets
}

#[cfg(target_family = "wasm")]
fn assets() -> web_assets::WebAssets {
    web_assets::WebAssets
}

#[derive(Clone, Copy)]
enum RunMode {
    Workspace,
    #[cfg(not(target_family = "wasm"))]
    Narrow,
    #[cfg(not(target_family = "wasm"))]
    Gallery,
    #[cfg(not(target_family = "wasm"))]
    GalleryNarrow,
}

impl RunMode {
    #[cfg(not(target_family = "wasm"))]
    fn from_args() -> Self {
        let arguments = std::env::args().collect::<Vec<_>>();
        let gallery = arguments.iter().any(|argument| argument == "--gallery");
        let narrow = arguments.iter().any(|argument| argument == "--narrow");
        if gallery && narrow {
            Self::GalleryNarrow
        } else if gallery {
            Self::Gallery
        } else if narrow {
            Self::Narrow
        } else {
            Self::Workspace
        }
    }

    fn window_options(self) -> WindowOptions {
        #[cfg(target_family = "wasm")]
        {
            let _ = self;
            WindowOptions::default()
        }

        #[cfg(not(target_family = "wasm"))]
        {
            self.native_window_options()
        }
    }

    #[cfg(not(target_family = "wasm"))]
    fn native_window_options(self) -> WindowOptions {
        let viewport = match self {
            Self::Workspace => size(px(1180.), px(800.)),
            Self::Narrow => size(px(620.), px(780.)),
            Self::Gallery => size(px(1040.), px(940.)),
            Self::GalleryNarrow => size(px(620.), px(1000.)),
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
