# tesseract-rs

Higher-level Rust bindings for [Tesseract OCR](https://github.com/tesseract-ocr/tesseract).

- [API documentation (docs.rs)](https://docs.rs/tesseract)
- [Crate on crates.io](https://crates.io/crates/tesseract)

## Requirements

- **Rust:** 1.88 or newer (Edition 2024)
- **System libraries:** Leptonica, Tesseract, `libclang` (for `bindgen`), and traineddata for the languages you recognize (e.g. `eng`).

### Debian / Ubuntu

```bash
sudo apt-get install libleptonica-dev libtesseract-dev clang tesseract-ocr-eng
```

> On Ubuntu 26.04, if `bindgen` picks a mismatched `libclang`, install `clang-21` and `libclang-21-dev` and set `CLANG_PATH=/usr/bin/clang-21` and `LIBCLANG_PATH=/usr/lib/llvm-21/lib`.

### macOS (Homebrew)

```bash
brew install tesseract leptonica pkg-config
```

### Windows

Install `tesseract` and `leptonica` via [vcpkg](https://github.com/microsoft/vcpkg) (see [`tesseract-sys`](https://crates.io/crates/tesseract-sys) and [`leptonica-sys`](https://crates.io/crates/leptonica-sys) for environment variable configuration).

## Usage

Add `tesseract` to your `Cargo.toml`:

```toml
[dependencies]
tesseract = "0.16"
```

One-shot OCR:

```rust
let text = tesseract::ocr("img.png", "eng")?;
println!("{text}");
```

Or use the builder API for finer control:

```rust
use tesseract::{PageSegMode, Tesseract};

let mut tess = Tesseract::new(None, Some("eng"))?
    .set_image("img.png")?
    .set_source_resolution(300)
    .set_variable("tessedit_char_blacklist", "z")?;
tess.set_page_seg_mode(PageSegMode::PsmAuto);

let text = tess.recognize()?.get_text()?;
println!("{text}");
```

## Feature Flags

- `tesseract_5_2` *(enabled by default)*: enables APIs requiring Tesseract 5.2+ (such as `Tesseract::new_with_data`).

If you are building against an older Tesseract version (less than 5.2), disable default features:

```toml
[dependencies]
tesseract = { version = "0.16", default-features = false }
```

## License

Licensed under the [MIT License](LICENSE).
