use std::{cell::Cell, future::pending, rc::Rc};

use gpui_kit::{
    AppContext as _, Bounds, Point, TestAppContext, WindowBounds, WindowOptions, px, size,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use matrix_workspace_client::{ComponentGallery, WorkspaceScreen, demo_presentation};
use matrix_workspace_core::{
    HomeserverDiscovery, HomeserverDiscoveryError, HomeserverDiscoveryFuture,
    HomeserverDiscoveryResult, SignInCapabilities, SignInProvider,
};

#[gpui_kit::test]
fn renders_desktop_and_narrow_workspace_layouts(cx: &mut TestAppContext) {
    for (width, sidebar_count) in [(1180., 1), (620., 0)] {
        cx.update(gpui_kit::init);
        let (window, _) = cx.update(|cx| {
            gpui_kit::open_window(window_options(width, 780.), cx, |window, cx| {
                cx.new(|cx| {
                    WorkspaceScreen::new(
                        demo_presentation(),
                        fixed_discovery(Ok(discovery_result())),
                        window,
                        cx,
                    )
                })
            })
            .expect("workspace test window should open")
        });

        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find_all("conversation-sidebar").len(), sidebar_count);
            assert_eq!(window.find_all("message-composer").len(), 1);
            assert_eq!(window.find_all("homeserver-connection").len(), 1);
            assert_eq!(
                window.find_all_by_label("Message #general").len(),
                1,
                "the real multiline composer should remain accessible",
            );

            if width == 1180. {
                let input_id = window
                    .within("message-composer")
                    .find_by_label("Message #general")
                    .path()
                    .last()
                    .expect("the composer should have an observed input id")
                    .clone();
                window.within("message-composer").click(input_id, cx);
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
fn checks_a_homeserver_without_blocking_the_workspace(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (window, _) = cx.update(|cx| {
        gpui_kit::open_window(window_options(1180., 780.), cx, |window, cx| {
            cx.new(|cx| {
                WorkspaceScreen::new(
                    demo_presentation(),
                    fixed_discovery(Ok(discovery_result())),
                    window,
                    cx,
                )
            })
        })
        .expect("workspace test window should open")
    });

    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("homeserver-input", cx);
        window.input("matrix.example.org", cx);
        assert_eq!(window.find("homeserver-input").focused(), Some(true));
        assert_eq!(
            window.find("homeserver-input").value(),
            Some("matrix.example.org")
        );

        window.click("homeserver-check", cx);
        window.render_frame(cx);
        assert_eq!(
            window.find("homeserver-status").label(),
            Some("Discovering and checking the server…")
        );
        assert_eq!(window.find_all("message-composer").len(), 1);
    })
    .expect("workspace frame should render");

    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(
            window.find("homeserver-status").label(),
            Some(
                "Server available at https://matrix.example.org/ · 2 Matrix versions · Sign in with password, GitLab"
            )
        );
    })
    .expect("workspace success state should render");
}

#[gpui_kit::test]
fn shows_safe_homeserver_errors(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (window, _) = cx.update(|cx| {
        gpui_kit::open_window(window_options(620., 780.), cx, |window, cx| {
            cx.new(|cx| {
                WorkspaceScreen::new(
                    demo_presentation(),
                    fixed_discovery(Err(HomeserverDiscoveryError::InvalidInput)),
                    window,
                    cx,
                )
            })
        })
        .expect("workspace test window should open")
    });

    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("homeserver-check", cx);
    })
    .expect("workspace frame should render");
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(
            window.find("homeserver-status").label(),
            Some("Enter a server name or secure Matrix homeserver URL")
        );
    })
    .expect("workspace error state should render");
}

#[gpui_kit::test]
fn a_new_check_cancels_the_previous_request(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let first_request_cancelled = Rc::new(Cell::new(false));
    let discovery = Rc::new(SupersedingDiscovery {
        calls: Cell::new(0),
        first_request_cancelled: first_request_cancelled.clone(),
    });
    let (window, _) = cx.update(|cx| {
        gpui_kit::open_window(window_options(1180., 780.), cx, |window, cx| {
            cx.new(|cx| WorkspaceScreen::new(demo_presentation(), discovery, window, cx))
        })
        .expect("workspace test window should open")
    });

    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("homeserver-check", cx);
        window.render_frame(cx);
        assert_eq!(
            window.find("homeserver-status").label(),
            Some("Discovering and checking the server…")
        );
    })
    .expect("workspace frame should render");
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.click("homeserver-check", cx);
    })
    .expect("second request should start");
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(first_request_cancelled.get());
        assert_eq!(
            window.find("homeserver-status").label(),
            Some(
                "Server available at https://matrix.example.org/ · 2 Matrix versions · Sign in with password, GitLab"
            )
        );
    })
    .expect("latest request result should render");
}

#[gpui_kit::test]
fn shows_unavailable_and_unsupported_sign_in_methods(cx: &mut TestAppContext) {
    let cases = [
        (
            1180.,
            discovery_result_without_sign_in_methods(),
            "Server available at https://matrix.example.org/ · 2 Matrix versions · Sign-in methods unavailable; check again",
        ),
        (
            620.,
            discovery_result_with_unsupported_sign_in(),
            "Server available at https://matrix.example.org/ · 2 Matrix versions · No supported sign-in method advertised",
        ),
    ];

    for (width, result, expected) in cases {
        cx.update(gpui_kit::init);
        let (window, _) = cx.update(|cx| {
            gpui_kit::open_window(window_options(width, 780.), cx, |window, cx| {
                cx.new(|cx| {
                    WorkspaceScreen::new(
                        demo_presentation(),
                        fixed_discovery(Ok(result)),
                        window,
                        cx,
                    )
                })
            })
            .expect("workspace test window should open")
        });

        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click("homeserver-check", cx);
        })
        .expect("workspace frame should render");
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find("homeserver-status").label(), Some(expected));
        })
        .expect("sign-in availability should render");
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

struct FixedDiscovery(Result<HomeserverDiscoveryResult, HomeserverDiscoveryError>);

impl HomeserverDiscovery for FixedDiscovery {
    fn discover(&self, _input: String) -> HomeserverDiscoveryFuture {
        let result = self.0.clone();
        Box::pin(async move { result })
    }
}

struct SupersedingDiscovery {
    calls: Cell<usize>,
    first_request_cancelled: Rc<Cell<bool>>,
}

impl HomeserverDiscovery for SupersedingDiscovery {
    fn discover(&self, _input: String) -> HomeserverDiscoveryFuture {
        let call = self.calls.get();
        self.calls.set(call + 1);
        if call == 0 {
            let cancelled = DropSignal(self.first_request_cancelled.clone());
            Box::pin(async move {
                let _cancelled = cancelled;
                pending().await
            })
        } else {
            Box::pin(async { Ok(discovery_result()) })
        }
    }
}

struct DropSignal(Rc<Cell<bool>>);

impl Drop for DropSignal {
    fn drop(&mut self) {
        self.0.set(true);
    }
}

fn fixed_discovery(
    result: Result<HomeserverDiscoveryResult, HomeserverDiscoveryError>,
) -> Rc<dyn HomeserverDiscovery> {
    Rc::new(FixedDiscovery(result))
}

fn discovery_result() -> HomeserverDiscoveryResult {
    HomeserverDiscoveryResult::new(
        "https://matrix.example.org/".into(),
        vec!["v1.11".into(), "v1.12".into()],
    )
    .with_sign_in_capabilities(SignInCapabilities::new(
        true,
        true,
        vec![SignInProvider::new("gitlab".into(), "GitLab".into())],
        false,
    ))
}

fn discovery_result_without_sign_in_methods() -> HomeserverDiscoveryResult {
    HomeserverDiscoveryResult::new(
        "https://matrix.example.org/".into(),
        vec!["v1.11".into(), "v1.12".into()],
    )
}

fn discovery_result_with_unsupported_sign_in() -> HomeserverDiscoveryResult {
    discovery_result_without_sign_in_methods().with_sign_in_capabilities(SignInCapabilities::new(
        false,
        false,
        Vec::new(),
        true,
    ))
}
