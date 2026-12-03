#[cfg(target_family = "wasm")]
mod browser;

use std::{future::Future, pin::Pin};

use gpui_kit::App;
use matrix_workspace_core::OutgoingAttachment;

#[derive(Clone, Copy)]
pub(crate) enum PickerError {
    Unreadable,
    TooLarge,
}

impl PickerError {
    pub(crate) fn message(self) -> &'static str {
        match self {
            Self::Unreadable => "This file could not be opened.",
            Self::TooLarge => "Choose a file up to 32 MiB.",
        }
    }
}

type PickedAttachment =
    Pin<Box<dyn Future<Output = Result<Option<OutgoingAttachment>, PickerError>>>>;

#[cfg(target_family = "wasm")]
pub(crate) fn pick_attachment(room_id: String, _cx: &App) -> PickedAttachment {
    // The browser must open the selector within the original click or key event.
    let dialog = browser::FileInput::open();
    Box::pin(async move { dialog?.read(room_id).await })
}

#[cfg(not(target_family = "wasm"))]
pub(crate) fn pick_attachment(room_id: String, cx: &App) -> PickedAttachment {
    use std::{fs, io::Read};

    use gpui_kit::PathPromptOptions;
    use matrix_workspace_core::ATTACHMENT_BUFFER_LIMIT;

    let prompt = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: false,
        prompt: Some("Attach a file".into()),
    });
    let background = cx.background_executor().clone();
    Box::pin(async move {
        let paths = prompt
            .await
            .map_err(|_| PickerError::Unreadable)?
            .map_err(|_| PickerError::Unreadable)?;
        let Some(path) = paths.and_then(|paths| paths.into_iter().next()) else {
            return Ok(None);
        };
        background
            .spawn(async move {
                let name = path
                    .file_name()
                    .ok_or(PickerError::Unreadable)?
                    .to_string_lossy();
                let metadata = fs::metadata(&path).map_err(|_| PickerError::Unreadable)?;
                if !metadata.is_file() {
                    return Err(PickerError::Unreadable);
                }
                if metadata.len() > ATTACHMENT_BUFFER_LIMIT as u64 {
                    return Err(PickerError::TooLarge);
                }
                let file = fs::File::open(&path).map_err(|_| PickerError::Unreadable)?;
                let mut bytes = Vec::new();
                file.take((ATTACHMENT_BUFFER_LIMIT + 1) as u64)
                    .read_to_end(&mut bytes)
                    .map_err(|_| PickerError::Unreadable)?;
                OutgoingAttachment::new(room_id, &name, bytes)
                    .map(Some)
                    .ok_or(PickerError::TooLarge)
            })
            .await
    })
}
