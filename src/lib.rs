//! Higher-level Rust bindings for [Tesseract OCR](https://github.com/tesseract-ocr/tesseract).
//!
//! # Quick Start
//!
//! ```no_run
//! let text = tesseract::ocr("img.png", "eng")?;
//! println!("{text}");
//! # Ok::<(), tesseract::TesseractError>(())
//! ```
//!
//! For more control, construct a [`Tesseract`] instance and configure it before recognizing:
//!
//! ```no_run
//! use tesseract::{PageSegMode, Tesseract};
//!
//! let mut tess = Tesseract::new(None, Some("eng"))?
//!     .set_image("img.png")?
//!     .set_source_resolution(300)
//!     .set_variable("tessedit_char_blacklist", "z")?;
//! tess.set_page_seg_mode(PageSegMode::PsmAuto);
//!
//! let text = tess.recognize()?.get_text()?;
//! println!("{text}");
//! # Ok::<(), tesseract::TesseractError>(())
//! ```

pub extern crate tesseract_plumbing as plumbing;

use std::ffi::CString;
use std::ffi::NulError;
use std::os::raw::c_int;
use std::str;
use thiserror::Error;
mod page_seg_mode;

pub use page_seg_mode::PageSegMode;

use tesseract_sys::{
    TessOcrEngineMode, TessOcrEngineMode_OEM_DEFAULT, TessOcrEngineMode_OEM_LSTM_ONLY,
    TessOcrEngineMode_OEM_TESSERACT_LSTM_COMBINED, TessOcrEngineMode_OEM_TESSERACT_ONLY,
};

/// Errors returned when initializing a [`Tesseract`] instance.
#[derive(Debug, Error)]
pub enum InitializeError {
    #[error("Conversion to CString failed")]
    CStringError(#[from] NulError),
    #[error("TessBaseApi failed to initialize")]
    TessBaseAPIInitError(#[from] plumbing::TessBaseApiInitError),
}

/// Errors returned when loading an image from a file path.
#[derive(Debug, Error)]
pub enum SetImageError {
    #[error("Conversion to CString failed")]
    CStringError(#[from] NulError),
    #[error("Failed to read image")]
    PixReadError(#[from] plumbing::leptonica_plumbing::PixReadError),
}

/// Errors returned when setting a Tesseract variable.
#[derive(Debug, Error)]
pub enum SetVariableError {
    #[error("Conversion to CString failed")]
    CStringError(#[from] NulError),
    #[error("TessBaseApi failed to set variable")]
    TessBaseAPISetVariableError(#[from] plumbing::TessBaseApiSetVariableError),
}

/// Combined error type returned by convenience functions such as [`ocr`] and [`ocr_from_frame`].
#[derive(Debug, Error)]
pub enum TesseractError {
    #[error("Failed to initialize Tesseract")]
    InitializeError(#[from] InitializeError),
    #[error("Failed to set image")]
    SetImageError(#[from] SetImageError),
    #[error("Errored whilst recognizing")]
    RecognizeError(#[from] plumbing::TessBaseApiRecogniseError),
    #[error("Errored whilst getting text")]
    GetTextError(#[from] plumbing::TessBaseApiGetUtf8TextError),
    #[error("Errored whilst getting HOCR text")]
    GetHOCRTextError(#[from] plumbing::TessBaseApiGetHocrTextError),
    #[error("Errored whilst getting TSV text")]
    GetTsvTextError(#[from] plumbing::TessBaseApiGetTsvTextError),
    #[error("Errored whilst setting frame")]
    SetFrameError(#[from] plumbing::TessBaseApiSetImageSafetyError),
    #[error("Errored whilst setting image from mem")]
    SetImgFromMemError(#[from] plumbing::leptonica_plumbing::PixReadMemError),
    #[error("Errored whilst setting variable")]
    SetVariableError(#[from] SetVariableError),
}

/// OCR engine mode accepted by Tesseract.
///
/// See [`TessOcrEngineMode`](https://tesseract-ocr.github.io/tessapi/5.x/a01818.html#a04550a0ed1279562027bf2fc92c421aead84e1ef94e50df1622b4fcd189c6c00b).
pub enum OcrEngineMode {
    /// Specify this mode to indicate that any of the other modes should be
    /// automatically inferred from the variables in the language-specific
    /// config, command-line configs, or if not specified in any of the above
    /// should be set to the default `OEM_TESSERACT_ONLY`.
    Default,
    /// Run just the LSTM line recognizer.
    LstmOnly,
    /// Run the LSTM recognizer, but allow fallback to Tesseract when things
    /// get difficult. (Deprecated in Tesseract.)
    TesseractLstmCombined,
    /// Run Tesseract only - fastest. (Deprecated in Tesseract.)
    TesseractOnly,
}

impl OcrEngineMode {
    fn to_value(&self) -> TessOcrEngineMode {
        match *self {
            OcrEngineMode::Default => TessOcrEngineMode_OEM_DEFAULT,
            OcrEngineMode::LstmOnly => TessOcrEngineMode_OEM_LSTM_ONLY,
            OcrEngineMode::TesseractLstmCombined => TessOcrEngineMode_OEM_TESSERACT_LSTM_COMBINED,
            OcrEngineMode::TesseractOnly => TessOcrEngineMode_OEM_TESSERACT_ONLY,
        }
    }
}

/// High-level handle to a Tesseract OCR instance.
pub struct Tesseract(plumbing::TessBaseApi);

impl Tesseract {
    /// Initialize a new Tesseract instance using the given optional `datapath` and `language`.
    pub fn new(datapath: Option<&str>, language: Option<&str>) -> Result<Self, InitializeError> {
        let mut tess = Tesseract(plumbing::TessBaseApi::create());
        let datapath = match datapath {
            Some(i) => Some(CString::new(i)?),
            None => None,
        };
        let language = match language {
            Some(i) => Some(CString::new(i)?),
            None => None,
        };

        tess.0.init_2(datapath.as_deref(), language.as_deref())?;
        Ok(tess)
    }

    /// Initialize a new Tesseract instance with an explicit [`OcrEngineMode`].
    pub fn new_with_oem(
        datapath: Option<&str>,
        language: Option<&str>,
        oem: OcrEngineMode,
    ) -> Result<Self, InitializeError> {
        let mut tess = Tesseract(plumbing::TessBaseApi::create());
        let datapath = match datapath {
            Some(i) => Some(CString::new(i)?),
            None => None,
        };
        let language = match language {
            Some(i) => Some(CString::new(i)?),
            None => None,
        };

        tess.0
            .init_4(datapath.as_deref(), language.as_deref(), oem.to_value())?;
        Ok(tess)
    }

    /// Initialize a new Tesseract instance from in-memory traineddata bytes.
    #[cfg(feature = "tesseract_5_2")]
    pub fn new_with_data(
        data: &[u8],
        language: Option<&str>,
        oem: OcrEngineMode,
    ) -> Result<Self, InitializeError> {
        let mut tess = Tesseract(plumbing::TessBaseApi::create());
        let language = match language {
            Some(i) => Some(CString::new(i)?),
            None => None,
        };

        tess.0.init_1(data, language.as_deref(), oem.to_value())?;
        Ok(tess)
    }

    /// Load an image from `filename`.
    pub fn set_image(mut self, filename: &str) -> Result<Self, SetImageError> {
        let pix = plumbing::leptonica_plumbing::Pix::read(&CString::new(filename)?)?;
        self.0.set_image_2(&pix);
        Ok(self)
    }
    /// Provide raw pixel frame data to recognize.
    pub fn set_frame(
        mut self,
        frame_data: &[u8],
        width: i32,
        height: i32,
        bytes_per_pixel: i32,
        bytes_per_line: i32,
    ) -> Result<Self, plumbing::TessBaseApiSetImageSafetyError> {
        self.0
            .set_image(frame_data, width, height, bytes_per_pixel, bytes_per_line)?;
        Ok(self)
    }
    /// Load an encoded image (such as PNG or TIFF) from memory.
    pub fn set_image_from_mem(
        mut self,
        img: &[u8],
    ) -> Result<Self, plumbing::leptonica_plumbing::PixReadMemError> {
        let pix = plumbing::leptonica_plumbing::Pix::read_mem(img)?;
        self.0.set_image_2(&pix);
        Ok(self)
    }

    /// Restrict recognition to a rectangle within the image.
    pub fn set_rectangle(mut self, left: i32, top: i32, width: i32, height: i32) -> Self {
        self.0.set_rectangle(left, top, width, height);
        self
    }

    /// Set the resolution of the source image in pixels per inch (PPI).
    pub fn set_source_resolution(mut self, ppi: i32) -> Self {
        self.0.set_source_resolution(ppi);
        self
    }

    /// Set a Tesseract configuration variable by name and value.
    pub fn set_variable(mut self, name: &str, value: &str) -> Result<Self, SetVariableError> {
        self.0
            .set_variable(&CString::new(name)?, &CString::new(value)?)?;
        Ok(self)
    }
    /// Run recognition on the currently configured image.
    pub fn recognize(mut self) -> Result<Self, plumbing::TessBaseApiRecogniseError> {
        self.0.recognize()?;
        Ok(self)
    }
    /// Return the recognized text as UTF-8.
    pub fn get_text(&mut self) -> Result<String, plumbing::TessBaseApiGetUtf8TextError> {
        Ok(self
            .0
            .get_utf8_text()?
            .as_ref()
            .to_string_lossy()
            .into_owned())
    }
    /// Return the mean confidence value (0–100) for all words in the document.
    pub fn mean_text_conf(&mut self) -> i32 {
        self.0.mean_text_conf()
    }

    /// Get the text encoded as HTML with bounding box tags.
    ///
    /// See [img.html](https://github.com/antimatter15/tesseract-rs/blob/master/img.html) for an example.
    pub fn get_hocr_text(
        &mut self,
        page: c_int,
    ) -> Result<String, plumbing::TessBaseApiGetHocrTextError> {
        Ok(self
            .0
            .get_hocr_text(page)?
            .as_ref()
            .to_string_lossy()
            .into_owned())
    }

    /// Get the text encoded as TSV, including bounding boxes and confidence.
    ///
    /// See [`char* TessBaseAPI::GetTSVText`](https://github.com/tesseract-ocr/tesseract/blob/cdebe13d81e2ad2a83be533886750f5491b25262/src/api/baseapi.cpp#L1398).
    pub fn get_tsv_text(
        &mut self,
        page: c_int,
    ) -> Result<String, plumbing::TessBaseApiGetTsvTextError> {
        Ok(self
            .0
            .get_tsv_text(page)?
            .as_ref()
            .to_string_lossy()
            .into_owned())
    }

    /// Set the page segmentation mode used during recognition.
    pub fn set_page_seg_mode(&mut self, mode: PageSegMode) {
        self.0.set_page_seg_mode(mode.as_tess_page_seg_mode());
    }
}

/// Recognize text from an image file at `filename` using the given `language`.
pub fn ocr(filename: &str, language: &str) -> Result<String, TesseractError> {
    Ok(Tesseract::new(None, Some(language))?
        .set_image(filename)?
        .recognize()?
        .get_text()?)
}

/// Recognize text from a raw pixel frame buffer using the given `language`.
pub fn ocr_from_frame(
    frame_data: &[u8],
    width: i32,
    height: i32,
    bytes_per_pixel: i32,
    bytes_per_line: i32,
    language: &str,
) -> Result<String, TesseractError> {
    Ok(Tesseract::new(None, Some(language))?
        .set_frame(frame_data, width, height, bytes_per_pixel, bytes_per_line)?
        .recognize()?
        .get_text()?)
}

#[test]
fn ocr_test() -> Result<(), TesseractError> {
    assert_eq!(
        ocr("img.png", "eng")?,
        include_str!("../img.txt").to_string()
    );
    Ok(())
}

#[test]
fn ocr_from_frame_test() -> Result<(), TesseractError> {
    assert_eq!(
        ocr_from_frame(include_bytes!("../img.tiff"), 2256, 324, 3, 2256 * 3, "eng")?,
        include_str!("../img.txt").to_string()
    );
    Ok(())
}

#[test]
fn ocr_from_mem_with_ppi() -> Result<(), TesseractError> {
    let mut cube = Tesseract::new(None, Some("eng"))?
        .set_image_from_mem(include_bytes!("../img.tiff"))?
        .set_source_resolution(70);
    assert_eq!(&cube.get_text()?, include_str!("../img.txt"));
    Ok(())
}

#[test]
fn expanded_test() -> Result<(), TesseractError> {
    let mut cube = Tesseract::new(None, Some("eng"))?
        .set_image("img.png")?
        .set_variable("tessedit_char_blacklist", "z")?
        .recognize()?;
    assert_eq!(&cube.get_text()?, include_str!("../img.txt"));
    Ok(())
}

#[test]
fn hocr_test() -> Result<(), TesseractError> {
    let mut cube = Tesseract::new(None, Some("eng"))?.set_image("img.png")?;
    assert!(&cube.get_hocr_text(0)?.contains("<div class='ocr_page'"));
    Ok(())
}

#[test]
#[ignore] // Many systems do not have legacy Tesseract data available
fn oem_test() -> Result<(), TesseractError> {
    let only_tesseract_str =
        Tesseract::new_with_oem(None, Some("eng"), OcrEngineMode::TesseractOnly)?
            .set_image("img.png")?
            .recognize()?
            .get_text()?;

    let only_lstm_str = Tesseract::new_with_oem(None, Some("eng"), OcrEngineMode::LstmOnly)?
        .set_image("img.png")?
        .recognize()?
        .get_text()?;

    assert_ne!(only_tesseract_str, only_lstm_str);
    Ok(())
}

#[test]
fn oem_lstm_only_test() -> Result<(), TesseractError> {
    let only_lstm_str = Tesseract::new_with_oem(None, Some("eng"), OcrEngineMode::LstmOnly)?
        .set_image("img.png")?
        .recognize()?
        .get_text()?;

    assert_eq!(only_lstm_str, include_str!("../img.txt"));
    Ok(())
}

#[test]
fn initialize_with_none() {
    assert!(Tesseract::new(None, None).is_ok());
}

#[test]
fn tsv_test() -> Result<(), TesseractError> {
    let mut cube = Tesseract::new(None, Some("eng"))?.set_image("img.png")?;
    let tsv = cube.get_tsv_text(0)?;
    assert!(tsv.starts_with("1\t1\t0\t0\t0\t0\t"));
    assert!(tsv.contains("\tRust"));
    Ok(())
}

#[test]
fn set_rectangle_test() -> Result<(), TesseractError> {
    // Crop horizontally to the left portion of the image (x = 0..1000).
    let mut cube = Tesseract::new(None, Some("eng"))?
        .set_image("img.png")?
        .set_rectangle(0, 0, 1000, 324)
        .recognize()?;
    let text = cube.get_text()?;
    assert!(text.contains("Hundreds"), "unexpected text: {text:?}");
    assert!(text.contains("scalable"), "unexpected text: {text:?}");
    assert!(!text.contains("production"), "unexpected text: {text:?}");
    assert!(!text.contains("embedded"), "unexpected text: {text:?}");
    Ok(())
}

#[test]
fn mean_text_conf_test() -> Result<(), TesseractError> {
    let mut cube = Tesseract::new(None, Some("eng"))?
        .set_image("img.png")?
        .recognize()?;
    let conf = cube.mean_text_conf();
    assert!((50..=100).contains(&conf), "unexpected confidence: {conf}");
    Ok(())
}

#[test]
fn set_page_seg_mode_test() -> Result<(), TesseractError> {
    let mut cube = Tesseract::new(None, Some("eng"))?.set_image("img.png")?;
    cube.set_page_seg_mode(PageSegMode::PsmSingleColumn);
    let text = cube.recognize()?.get_text()?;
    assert_eq!(text.trim(), include_str!("../img.txt").trim());
    Ok(())
}

#[cfg(feature = "tesseract_5_2")]
#[test]
fn new_with_data_test() -> Result<(), TesseractError> {
    use std::path::PathBuf;

    let mut candidates = Vec::new();
    if let Ok(prefix) = std::env::var("TESSDATA_PREFIX") {
        candidates.push(PathBuf::from(prefix).join("eng.traineddata"));
    }
    candidates.extend([
        PathBuf::from("/usr/share/tesseract/tessdata/eng.traineddata"),
        PathBuf::from("/usr/share/tesseract-ocr/5/tessdata/eng.traineddata"),
        PathBuf::from("/usr/share/tesseract-ocr/4.00/tessdata/eng.traineddata"),
        PathBuf::from("/opt/homebrew/share/tessdata/eng.traineddata"),
        PathBuf::from("/usr/local/share/tessdata/eng.traineddata"),
    ]);

    let path = candidates
        .into_iter()
        .find(|p| p.exists())
        .expect("could not find eng.traineddata");
    let data = std::fs::read(path).expect("failed to read eng.traineddata");

    let text = Tesseract::new_with_data(&data, Some("eng"), OcrEngineMode::LstmOnly)?
        .set_image("img.png")?
        .recognize()?
        .get_text()?;
    assert_eq!(text, include_str!("../img.txt"));
    Ok(())
}
