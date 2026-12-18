pub fn remove_loading_screen() {
    #[cfg(target_arch = "wasm32")]
    {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(document) = window.document() else {
            return;
        };
        if let Some(loading) = document.get_element_by_id("loading-screen") {
            loading.remove();
        }
    }
}
