use matrix_workspace_core::{
    AppearancePreference, AppearancePreferenceStore, AppearanceStorageFuture,
    AppearanceStorageUnavailable,
};

pub(crate) struct AppearanceStore;

impl AppearanceStore {
    pub(crate) fn new(_: &gpui_kit::App) -> Self {
        Self
    }
}

impl AppearancePreferenceStore for AppearanceStore {
    fn load(&self) -> AppearanceStorageFuture<AppearancePreference> {
        Box::pin(async {
            let value = storage()?
                .get_item(STORAGE_KEY)
                .map_err(|_| AppearanceStorageUnavailable)?;
            Ok(value.as_deref().map_or(
                AppearancePreference::System,
                AppearancePreference::from_storage,
            ))
        })
    }

    fn save(&self, preference: AppearancePreference) -> AppearanceStorageFuture<()> {
        Box::pin(async move {
            storage()?
                .set_item(STORAGE_KEY, preference.storage_value())
                .map_err(|_| AppearanceStorageUnavailable)
        })
    }
}

const STORAGE_KEY: &str = "matrix-workspace-client.appearance";

fn storage() -> Result<web_sys::Storage, AppearanceStorageUnavailable> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .ok_or(AppearanceStorageUnavailable)
}
