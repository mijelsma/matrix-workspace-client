// The web shell serves no runtime icon directory. Bundle the GPUI Kit assets
// used by the appearance menu and password visibility toggle.
gpui_kit::assets::icon_assets!(pub(crate) WebAssets, [Check, Eye, EyeOff]);

#[cfg(test)]
mod tests {
    use gpui_kit::AssetSource as _;

    use super::WebAssets;

    #[test]
    fn embeds_the_appearance_and_password_icons() {
        for path in ["icons/check.svg", "icons/eye.svg", "icons/eye-off.svg"] {
            let icon = WebAssets.load(path).unwrap().expect(path);
            assert!(icon.starts_with(b"<svg"), "{path}");
        }
    }
}
