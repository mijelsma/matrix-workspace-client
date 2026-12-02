use std::{future::Future, pin::Pin};

pub(crate) fn run_sdk_operation<T: 'static, E: 'static>(
    operation: impl Future<Output = Result<T, E>> + 'static,
    _interrupted: E,
) -> Pin<Box<dyn Future<Output = Result<T, E>>>> {
    #[cfg(not(target_family = "wasm"))]
    {
        Box::pin(operation)
    }

    #[cfg(target_family = "wasm")]
    Box::pin(async move {
        use std::{future::poll_fn, pin::pin, task::Poll};

        use futures_channel::oneshot;

        let (mut sender, receiver) = oneshot::channel();
        // IndexedDB requests must resume within the current event-loop task.
        // Drive the SDK future on the microtask queue and return only its result
        // to the caller's executor.
        wasm_bindgen_futures::spawn_local(async move {
            let mut operation = pin!(operation);
            let result = poll_fn(|cx| {
                if sender.poll_canceled(cx).is_ready() {
                    return Poll::Ready(None);
                }
                operation.as_mut().poll(cx).map(Some)
            })
            .await;
            if let Some(result) = result {
                let _ = sender.send(result);
            }
        });
        receiver.await.map_err(|_| _interrupted)?
    })
}
