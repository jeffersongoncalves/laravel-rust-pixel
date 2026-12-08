//! Meta (Facebook) Pixel for Laravel for Rust, configured from the database.
//!
//! [`PixelSettings`] is stored with
//! [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings) in the
//! same `pixel` group as the PHP package. [`render`] returns the HTML for your layout.

#[allow(unused_imports)]
use laravel_rust_settings::Settings;
use serde::{Deserialize, Serialize};

/// HTML-escape text for content and quoted attributes.
#[allow(dead_code)]
fn e(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// A JSON value safe inside a `<script>` (Laravel's `Js::from` / `@json` with the HEX flags).
#[allow(dead_code)]
fn js(value: impl Serialize) -> String {
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

#[allow(dead_code)]
fn nonce_attribute(nonce: Option<&str>) -> String {
    nonce.map_or_else(String::new, |nonce| format!(" nonce=\"{}\"", e(nonce)))
}

/// The `pixel` settings group.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PixelSettings {
    /// Meta Pixel ID. Empty = no script.
    pub pixel_id: Option<String>,
}

impl Settings for PixelSettings {
    const GROUP: &'static str = "pixel";
}

fn id(settings: &PixelSettings) -> Option<&str> {
    settings.pixel_id.as_deref().filter(|id| !id.is_empty())
}

/// The Meta Pixel base code with a `PageView`, or `""` without a pixel ID.
#[must_use]
pub fn script(settings: &PixelSettings, nonce: Option<&str>) -> String {
    let Some(id) = id(settings) else {
        return String::new();
    };
    format!(
        r"<!-- Facebook Pixel Code -->
<script{}>
    !function(f,b,e,v,n,t,s)
    {{if(f.fbq)return;n=f.fbq=function(){{n.callMethod?
        n.callMethod.apply(n,arguments):n.queue.push(arguments)}};
        if(!f._fbq)f._fbq=n;n.push=n;n.loaded=!0;n.version='2.0';
        n.queue=[];t=b.createElement(e);t.async=!0;
        t.src=v;s=b.getElementsByTagName(e)[0];
        s.parentNode.insertBefore(t,s)}}(window, document,'script',
        'https://connect.facebook.net/en_US/fbevents.js');
    fbq('init', '{}');
    fbq('track', 'PageView');
</script>
<!-- End Facebook Pixel Code -->",
        nonce_attribute(nonce),
        e(id)
    )
}

/// The `<noscript>` image fallback. Leave it out when a cookie banner holds the pixel until
/// consent.
#[must_use]
pub fn noscript(settings: &PixelSettings) -> String {
    id(settings).map_or_else(String::new, |id| {
        format!(
            r#"<noscript><img height="1" width="1" style="display:none" src="https://www.facebook.com/tr?id={}&amp;ev=PageView&amp;noscript=1"/></noscript>"#,
            e(id)
        )
    })
}

/// [`script`] with the stored settings and the request's CSP nonce
/// (`laravel::view::csp_nonce`, set by e.g. laravel-rust-security-headers).
///
/// # Errors
///
/// When the settings can't be read.
pub async fn render() -> laravel::Result<String> {
    let settings = laravel_rust_settings::get::<PixelSettings>().await?;
    Ok(script(&settings, laravel::view::csp_nonce().as_deref()))
}
