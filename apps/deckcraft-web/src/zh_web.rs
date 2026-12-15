//! Downstream Simplified Chinese web font loader (iSlide fork).
//!
//! Kept in an isolated module so upstream `web.rs` stays easy to merge.
//! If upstream `craft-fonts` later embeds a Simplified Chinese (`"Hans"`) face on `wasm32`,
//! [`ensure_hans_font`] automatically skips fetching the external font.

use deckcraft_ui_egui::{SlideApp, i18n};
use wasm_bindgen::JsCast as _;
use wasm_bindgen_futures::JsFuture;

const FONT_URL: &str = "./fonts/NotoSansSC-Regular.ttf";
const FONT_SRI: &str = "sha256-RQYlyNRqs9+Xt5BN7ZVewnRtF+x2dAyx6R0bpjoPia8=";

/// Ensure Simplified Chinese glyphs are available before layout on `wasm32`.
///
/// Sets the initial UI language to the system/default locale, then loads the same-origin
/// font when `zh-hans` is offered and no `"Hans"` face is already bundled by upstream.
pub async fn ensure_hans_font() -> Result<(), &'static str> {
    i18n::set_current(i18n::system_lang());
    if i18n::Lang::from_code("zh-hans").is_none() || SlideApp::has_bundled_hans_font() {
        return Ok(());
    }
    if let Err(error) = fetch_hans().await {
        let message = i18n::t("Could not load the Chinese font. Check the fonts directory and reload the page.");
        log::error!("{message} {error:?}");
        return Err(message);
    }
    Ok(())
}

async fn fetch_hans() -> Result<(), wasm_bindgen::JsValue> {
    let window = web_sys::window().ok_or_else(|| wasm_bindgen::JsValue::from_str("no window"))?;
    let init = web_sys::RequestInit::new();
    init.set_integrity(FONT_SRI);
    let response = JsFuture::from(window.fetch_with_str_and_init(FONT_URL, &init)).await?.dyn_into::<web_sys::Response>()?;
    if !response.ok() {
        return Err(response.status_text().into());
    }
    let buffer = JsFuture::from(response.array_buffer()?).await?;
    if !SlideApp::register_web_font(js_sys::Uint8Array::new(&buffer).to_vec()) {
        return Err("invalid font".into());
    }
    Ok(())
}
