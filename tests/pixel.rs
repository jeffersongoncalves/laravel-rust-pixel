use laravel_rust_pixel::{PixelSettings, noscript, script};

#[test]
fn renders_the_pixel_and_its_fallback() {
    let settings = PixelSettings {
        pixel_id: Some("123456".into()),
    };
    let html = script(&settings, Some("n"));
    assert!(html.contains(r#"<script nonce="n">"#));
    assert!(html.contains("fbq('init', '123456');"));
    assert!(noscript(&settings).contains("tr?id=123456&amp;ev=PageView"));
}

#[test]
fn renders_nothing_without_a_pixel_id() {
    assert_eq!(script(&PixelSettings::default(), None), "");
    assert_eq!(noscript(&PixelSettings::default()), "");
}
