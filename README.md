![Laravel Rust Pixel](banners/laravel-rust-pixel.png)

# Laravel Rust Pixel

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-pixel?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-pixel/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-pixel/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-pixel/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-pixel?style=flat-square)](LICENSE.md)

[Meta (Facebook) Pixel](https://www.facebook.com/business/tools/meta-pixel) for [Laravel for Rust](https://laravel.com/rust), with its settings stored in the database: change them without a deploy.

Rust port of [jeffersongoncalves/laravel-pixel](https://github.com/jeffersongoncalves/laravel-pixel). The settings live in the same `settings` rows (group `pixel`), through [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings), so a PHP app and a Rust app can share them.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-pixel = "0.1"
jeffersongoncalves-laravel-rust-settings = "0.1"
```

Register the settings provider (it creates the `settings` table):

```rust
providers.add(laravel_rust_settings::SettingsServiceProvider);
```

## Usage

```rust
use laravel_rust_pixel::PixelSettings;

laravel_rust_settings::save(&PixelSettings { pixel_id: Some("1234567890".into()) }).await?;

// in your layout's <head>; "" without a pixel ID
let pixel = laravel_rust_pixel::render().await?;
let fallback = laravel_rust_pixel::noscript(&laravel_rust_settings::get::<PixelSettings>().await?);
```

`render` adds the request's CSP nonce (`laravel::view::csp_nonce()`, set by [laravel-rust-security-headers](https://github.com/jeffersongoncalves/laravel-rust-security-headers)). `script(&settings, nonce)` renders from given settings.

The `<noscript>` image can't wait for consent: leave it out when a cookie banner holds the pixel until the visitor agrees, as the PHP package does.

## Settings

| Setting | Default | Meaning |
|---|---|---|
| `pixel_id` | `None` | Meta Pixel ID. Empty renders nothing. |

Missing rows read as the defaults above (the PHP settings migration's values).

## Errors

`render` fails when the settings can't be read.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
