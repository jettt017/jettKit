use std::collections::{BTreeMap, HashSet, VecDeque};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::UNIX_EPOCH;

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, GenericImageView, ImageFormat, Rgb, RgbImage};
use lopdf::{dictionary, Document, Object, ObjectId, Stream};
use pdfium_render::prelude::{PdfRenderConfig, Pdfium};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::files::{
    cleanup_temp_file, resolve_non_colliding_path, temp_output_path, validate_output_dir,
};

/// Pages larger than 50 inches (3600 pt) in either dimension are flagged as oversized.
const OVERSIZED_PAGE_PT: f64 = 3600.0;

#[derive(Debug, Error)]
pub enum PdfEngineError {
    #[error("Source PDF file not found: {0}")]
    SourceNotFound(String),
    #[error("PDF is encrypted or password-protected and cannot be modified: {0}")]
    Encrypted(String),
    #[error("Failed to decode PDF (corrupt or unsupported structure): {0}")]
    Decode(String),
    #[error("Invalid page range: {0}")]
    InvalidPageRange(String),
    #[error("Invalid input: {0}")]
    InvalidInput(String),
    #[error("Output validation failed: {0}")]
    Validation(String),
    #[error("Output folder unavailable: {0}")]
    OutputDir(String),
    #[error("PDFium runtime (pdfium.dll) is not available locally: {0}")]
    PdfiumUnavailable(String),
    #[error("Task cancelled")]
    Cancelled,
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

impl PdfEngineError {
    pub fn error_code(&self) -> &'static str {
        match self {
            PdfEngineError::SourceNotFound(_) => "source_not_found",
            PdfEngineError::Encrypted(_) => "pdf_encrypted",
            PdfEngineError::Decode(_) => "decode_error",
            PdfEngineError::InvalidPageRange(_) => "invalid_page_range",
            PdfEngineError::InvalidInput(_) => "invalid_input",
            PdfEngineError::Validation(_) => "validation_failed",
            PdfEngineError::OutputDir(_) => "output_dir_unavailable",
            PdfEngineError::PdfiumUnavailable(_) => "pdfium_unavailable",
            PdfEngineError::Cancelled => "cancelled",
            PdfEngineError::Io(_) => "io_error",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfEngineCapabilities {
    pub lopdf_version: String,
    pub structural_ops_available: bool,
    pub pdfium_available: bool,
    pub pdfium_path: Option<String>,
    pub notes: String,
}

static PDFIUM_CAPABILITY_CACHE: OnceLock<PdfEngineCapabilities> = OnceLock::new();

/// Lazily detects PDF engine capabilities:
/// - `lopdf` is compiled in (pure Rust), so structural operations (inspect, merge, split, reorder) are always available.
/// - `pdfium.dll` is detected lazily on demand; if absent, non-PDFium features continue working normally.
pub fn get_pdf_capabilities() -> &'static PdfEngineCapabilities {
    PDFIUM_CAPABILITY_CACHE.get_or_init(detect_pdf_capabilities_uncached)
}

fn detect_pdf_capabilities_uncached() -> PdfEngineCapabilities {
    let pdfium_path = find_pdfium_library();
    let pdfium_available = pdfium_path.is_some();
    let notes = if pdfium_available {
        "lopdf 0.34 (structure) + pdfium.dll (page rendering) ready locally".to_string()
    } else {
        "lopdf 0.34 active for Inspect, Merge, Split, Reorder, Rotate, Images-to-PDF, Compress. pdfium.dll not found locally (optional; needed only for PDF-to-Images & page thumbnails).".to_string()
    };

    PdfEngineCapabilities {
        lopdf_version: "0.34".to_string(),
        structural_ops_available: true,
        pdfium_available,
        pdfium_path: pdfium_path.map(|p| p.display().to_string()),
        notes,
    }
}

fn find_pdfium_library() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    const LIB_NAME: &str = "pdfium.dll";
    #[cfg(not(target_os = "windows"))]
    const LIB_NAME: &str = "libpdfium.so";

    if let Ok(explicit) = std::env::var("PDFIUM_PATH") {
        let p = PathBuf::from(explicit);
        if p.is_file() {
            return Some(p);
        }
        let joined = p.join(LIB_NAME);
        if joined.is_file() {
            return Some(joined);
        }
    }

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidates = [
                dir.join(LIB_NAME),
                dir.join("resources").join(LIB_NAME),
                dir.join("bin").join(LIB_NAME),
            ];
            for candidate in candidates {
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }

    if let Ok(cwd) = std::env::current_dir() {
        let candidate = cwd.join(LIB_NAME);
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join(LIB_NAME);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    None
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfPageDimension {
    pub page: u32,
    pub width_pt: f64,
    pub height_pt: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfInspectResult {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub pdf_version: String,
    pub page_count: u32,
    pub is_encrypted: bool,
    pub has_signature: bool,
    pub has_forms: bool,
    pub has_hyperlinks: bool,
    pub has_outlines: bool,
    pub has_oversized_pages: bool,
    pub page_dimensions: Vec<PdfPageDimension>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfMergeOptions {
    pub output_dir: String,
    pub output_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PdfSplitMode {
    /// Extract selected page ranges into a single PDF file.
    Range,
    /// Split each selected page (or all pages if range is empty) into its own PDF file.
    PerPage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfSplitOptions {
    pub mode: PdfSplitMode,
    /// Page range expression such as `"1-3, 5, 8-10"`. Optional when `mode == PerPage`.
    pub page_ranges: Option<String>,
    pub output_dir: String,
    pub output_prefix: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfReorderOptions {
    /// 1-based page numbers in the desired output order. Omitted pages are deleted.
    pub page_order: Vec<u32>,
    pub output_dir: String,
    pub output_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfOperationOutput {
    pub output_name: String,
    pub output_path: PathBuf,
    pub output_bytes: u64,
    pub page_count: u32,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfMultiOutput {
    pub outputs: Vec<PdfOperationOutput>,
    pub total_bytes: u64,
    pub warnings: Vec<String>,
}

/// Inspects a PDF file without modifying it.
/// Detects encryption, digital signatures, interactive forms, hyperlinks, bookmarks, and oversized pages.
pub fn inspect_pdf(path: &Path) -> Result<PdfInspectResult, PdfEngineError> {
    if !path.exists() {
        return Err(PdfEngineError::SourceNotFound(path.display().to_string()));
    }

    let metadata = fs::metadata(path)?;
    let size_bytes = metadata.len();
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("document.pdf")
        .to_string();

    let doc = load_pdf_document(path)?;
    let is_encrypted = is_document_encrypted(&doc);
    let pages = doc.get_pages();
    let page_count = pages.len() as u32;

    let mut page_dimensions = Vec::with_capacity(pages.len());
    let mut has_oversized_pages = false;
    for (&page_num, &page_id) in &pages {
        let (w, h) = resolve_page_media_box(&doc, page_id).unwrap_or((612.0, 792.0));
        if w > OVERSIZED_PAGE_PT || h > OVERSIZED_PAGE_PT {
            has_oversized_pages = true;
        }
        page_dimensions.push(PdfPageDimension {
            page: page_num,
            width_pt: w,
            height_pt: h,
        });
    }

    let features = detect_document_features(&doc);
    let mut warnings = Vec::new();
    if is_encrypted {
        warnings.push(
            "PDF ini terenkripsi/berkata sandi dan tidak dapat dimodifikasi sebelum dekripsi."
                .to_string(),
        );
    }
    if features.has_signature {
        warnings.push(
            "PDF memiliki tanda tangan digital; memodifikasi dokumen dapat membatalkan validitas tanda tangan."
                .to_string(),
        );
    }
    if features.has_forms {
        warnings.push(
            "PDF memiliki formulir interaktif (AcroForm); sebagian field formulir berpotensi hilang saat digabung atau dipisah."
                .to_string(),
        );
    }
    if features.has_hyperlinks {
        warnings.push(
            "PDF memiliki tautan (hyperlink/anotasi); sebagian tautan internal berpotensi berubah setelah manipulasi halaman."
                .to_string(),
        );
    }
    if features.has_outlines {
        warnings.push(
            "PDF memiliki daftar isi/bookmark (Outlines); struktur bookmark berpotensi tidak terbawa penuh."
                .to_string(),
        );
    }
    if has_oversized_pages {
        warnings.push(
            "PDF memiliki halaman berdimensi sangat besar (> 50 inci); proses render mungkin membutuhkan memori ekstra."
                .to_string(),
        );
    }

    Ok(PdfInspectResult {
        name,
        path: path.display().to_string(),
        size_bytes,
        pdf_version: doc.version.clone(),
        page_count,
        is_encrypted,
        has_signature: features.has_signature,
        has_forms: features.has_forms,
        has_hyperlinks: features.has_hyperlinks,
        has_outlines: features.has_outlines,
        has_oversized_pages,
        page_dimensions,
        warnings,
    })
}

/// Parses a human-readable 1-based page range string such as `"1-3, 5, 8-10"`.
/// Preserves the requested order and deduplicates repeated page numbers.
pub fn parse_page_ranges(spec: &str, total_pages: u32) -> Result<Vec<u32>, PdfEngineError> {
    if total_pages == 0 {
        return Err(PdfEngineError::InvalidPageRange(
            "Document has no pages".to_string(),
        ));
    }

    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return Err(PdfEngineError::InvalidPageRange(
            "Page range cannot be empty".to_string(),
        ));
    }

    let mut result = Vec::new();
    let mut seen = HashSet::new();

    for raw_part in trimmed.split(',') {
        let part = raw_part.trim();
        if part.is_empty() {
            return Err(PdfEngineError::InvalidPageRange(format!(
                "Empty segment in page range '{}'",
                spec
            )));
        }

        if let Some((start_str, end_str)) = part.split_once('-') {
            if end_str.contains('-') {
                return Err(PdfEngineError::InvalidPageRange(format!(
                    "Malformed range segment '{}'",
                    part
                )));
            }
            let start: u32 = start_str.trim().parse().map_err(|_| {
                PdfEngineError::InvalidPageRange(format!("Invalid start page in '{}'", part))
            })?;
            let end: u32 = end_str.trim().parse().map_err(|_| {
                PdfEngineError::InvalidPageRange(format!("Invalid end page in '{}'", part))
            })?;

            if start == 0 || end == 0 {
                return Err(PdfEngineError::InvalidPageRange(
                    "Page numbers start at 1".to_string(),
                ));
            }
            if start > end {
                return Err(PdfEngineError::InvalidPageRange(format!(
                    "Start page ({}) is greater than end page ({}) in '{}'",
                    start, end, part
                )));
            }
            if end > total_pages {
                return Err(PdfEngineError::InvalidPageRange(format!(
                    "Page {} exceeds total page count ({})",
                    end, total_pages
                )));
            }

            for p in start..=end {
                if seen.insert(p) {
                    result.push(p);
                }
            }
        } else {
            let page: u32 = part.parse().map_err(|_| {
                PdfEngineError::InvalidPageRange(format!("Invalid page number '{}'", part))
            })?;
            if page == 0 {
                return Err(PdfEngineError::InvalidPageRange(
                    "Page numbers start at 1".to_string(),
                ));
            }
            if page > total_pages {
                return Err(PdfEngineError::InvalidPageRange(format!(
                    "Page {} exceeds total page count ({})",
                    page, total_pages
                )));
            }
            if seen.insert(page) {
                result.push(page);
            }
        }
    }

    if result.is_empty() {
        return Err(PdfEngineError::InvalidPageRange(
            "No valid pages selected".to_string(),
        ));
    }

    Ok(result)
}

/// Merges multiple PDF files in order while preserving selectable/searchable text and page resources.
/// Never overwrites original files; writes to a `.jettkit-tmp-*` file, validates with `lopdf`, then atomically renames.
pub fn merge_pdfs<F>(
    sources: &[PathBuf],
    options: &PdfMergeOptions,
    job_id: &str,
    cancel_flag: &AtomicBool,
    mut on_progress: F,
) -> Result<PdfOperationOutput, PdfEngineError>
where
    F: FnMut(u32, u32),
{
    if sources.len() < 2 {
        return Err(PdfEngineError::InvalidInput(
            "Merge requires at least 2 PDF files".to_string(),
        ));
    }

    let output_dir = PathBuf::from(&options.output_dir);
    validate_output_dir(&output_dir).map_err(|e| PdfEngineError::OutputDir(e.to_string()))?;

    let mut loaded_docs = Vec::with_capacity(sources.len());
    let mut warnings = Vec::new();
    let mut total_pages: u32 = 0;

    for source in sources {
        check_cancelled(cancel_flag)?;
        if !source.exists() {
            return Err(PdfEngineError::SourceNotFound(source.display().to_string()));
        }
        let doc = load_pdf_document(source)?;
        if is_document_encrypted(&doc) {
            return Err(PdfEngineError::Encrypted(source.display().to_string()));
        }
        let pages = doc.get_pages();
        if pages.is_empty() {
            return Err(PdfEngineError::Decode(format!(
                "PDF has 0 pages: {}",
                source.display()
            )));
        }
        collect_feature_warnings(&doc, &mut warnings);
        total_pages += pages.len() as u32;
        loaded_docs.push(doc);
    }

    let mut merged = Document::with_version("1.5");
    let mut max_id: u32 = 1;
    let mut ordered_page_ids: Vec<ObjectId> = Vec::with_capacity(total_pages as usize);
    let mut processed_pages: u32 = 0;

    for mut doc in loaded_docs {
        check_cancelled(cancel_flag)?;
        // Materialize inherited MediaBox & Resources onto each page before re-parenting.
        let page_ids: Vec<ObjectId> = doc.get_pages().values().copied().collect();
        for &pid in &page_ids {
            materialize_inherited_page_attrs(&mut doc, pid);
        }

        doc.renumber_objects_with(max_id);
        max_id = doc.max_id + 1;

        let renumbered_pages: Vec<ObjectId> = doc.get_pages().values().copied().collect();
        for (obj_id, obj) in doc.objects {
            merged.objects.insert(obj_id, obj);
        }

        for pid in renumbered_pages {
            check_cancelled(cancel_flag)?;
            ordered_page_ids.push(pid);
            processed_pages += 1;
            on_progress(processed_pages, total_pages);
        }
    }

    merged.max_id = max_id;
    let pages_id = merged.new_object_id();
    let kids: Vec<Object> = ordered_page_ids
        .iter()
        .map(|&id| Object::Reference(id))
        .collect();

    for &pid in &ordered_page_ids {
        if let Ok(Object::Dictionary(dict)) = merged.get_object_mut(pid) {
            dict.set("Parent", Object::Reference(pages_id));
        }
    }

    merged.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Count" => ordered_page_ids.len() as i64,
            "Kids" => kids,
        }),
    );

    let catalog_id = merged.new_object_id();
    merged.objects.insert(
        catalog_id,
        Object::Dictionary(dictionary! {
            "Type" => "Catalog",
            "Pages" => Object::Reference(pages_id),
        }),
    );
    merged.trailer.set("Root", Object::Reference(catalog_id));

    let stem = options
        .output_name
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim_end_matches(".pdf").to_string())
        .unwrap_or_else(|| {
            let first_stem = sources[0]
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("merged");
            format!("{}_merged", first_stem)
        });

    let temp_path = temp_output_path(&output_dir, job_id, "pdf");
    let final_path = resolve_non_colliding_path(&output_dir, &stem, "pdf");

    save_validate_and_rename(&mut merged, &temp_path, &final_path, total_pages, cancel_flag)?;
    let output_bytes = fs::metadata(&final_path)?.len();
    let output_name = final_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("merged.pdf")
        .to_string();

    Ok(PdfOperationOutput {
        output_name,
        output_path: final_path,
        output_bytes,
        page_count: total_pages,
        warnings,
    })
}

/// Splits a PDF by page range (into one PDF) or per page (into individual PDFs).
/// Preserves selectable/searchable text and never overwrites the original file.
pub fn split_pdf<F>(
    source: &Path,
    options: &PdfSplitOptions,
    job_id: &str,
    cancel_flag: &AtomicBool,
    mut on_progress: F,
) -> Result<PdfMultiOutput, PdfEngineError>
where
    F: FnMut(u32, u32),
{
    check_cancelled(cancel_flag)?;
    if !source.exists() {
        return Err(PdfEngineError::SourceNotFound(source.display().to_string()));
    }

    let output_dir = PathBuf::from(&options.output_dir);
    validate_output_dir(&output_dir).map_err(|e| PdfEngineError::OutputDir(e.to_string()))?;

    let source_doc = load_pdf_document(source)?;
    if is_document_encrypted(&source_doc) {
        return Err(PdfEngineError::Encrypted(source.display().to_string()));
    }

    let total_source_pages = source_doc.get_pages().len() as u32;
    if total_source_pages == 0 {
        return Err(PdfEngineError::Decode(format!(
            "PDF has 0 pages: {}",
            source.display()
        )));
    }

    let mut warnings = Vec::new();
    collect_feature_warnings(&source_doc, &mut warnings);

    let selected_pages = match (&options.mode, options.page_ranges.as_deref()) {
        (PdfSplitMode::Range, Some(spec)) => parse_page_ranges(spec, total_source_pages)?,
        (PdfSplitMode::Range, None) => {
            return Err(PdfEngineError::InvalidPageRange(
                "Page range is required for Range split mode".to_string(),
            ));
        }
        (PdfSplitMode::PerPage, Some(spec)) if !spec.trim().is_empty() => {
            parse_page_ranges(spec, total_source_pages)?
        }
        (PdfSplitMode::PerPage, _) => (1..=total_source_pages).collect(),
    };

    let base_stem = options
        .output_prefix
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim_end_matches(".pdf").to_string())
        .unwrap_or_else(|| {
            source
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("split")
                .to_string()
        });

    match options.mode {
        PdfSplitMode::Range => {
            let mut extracted = build_reordered_document(&source_doc, &selected_pages, cancel_flag)?;
            on_progress(selected_pages.len() as u32, selected_pages.len() as u32);

            let stem = format!("{}_split", base_stem);
            let temp_path = temp_output_path(&output_dir, job_id, "pdf");
            let final_path = resolve_non_colliding_path(&output_dir, &stem, "pdf");
            save_validate_and_rename(
                &mut extracted,
                &temp_path,
                &final_path,
                selected_pages.len() as u32,
                cancel_flag,
            )?;

            let output_bytes = fs::metadata(&final_path)?.len();
            let output_name = final_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("split.pdf")
                .to_string();

            Ok(PdfMultiOutput {
                outputs: vec![PdfOperationOutput {
                    output_name,
                    output_path: final_path,
                    output_bytes,
                    page_count: selected_pages.len() as u32,
                    warnings: warnings.clone(),
                }],
                total_bytes: output_bytes,
                warnings,
            })
        }
        PdfSplitMode::PerPage => {
            let total_steps = selected_pages.len() as u32;
            let mut outputs = Vec::with_capacity(selected_pages.len());
            let mut total_bytes = 0u64;

            for (idx, &page_num) in selected_pages.iter().enumerate() {
                check_cancelled(cancel_flag)?;
                let mut single_doc =
                    build_reordered_document(&source_doc, &[page_num], cancel_flag)?;
                let stem = format!("{}_page_{:03}", base_stem, page_num);
                let step_job_id = format!("{}-p{}", job_id, page_num);
                let temp_path = temp_output_path(&output_dir, &step_job_id, "pdf");
                let final_path = resolve_non_colliding_path(&output_dir, &stem, "pdf");

                save_validate_and_rename(&mut single_doc, &temp_path, &final_path, 1, cancel_flag)?;

                let output_bytes = fs::metadata(&final_path)?.len();
                let output_name = final_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("page.pdf")
                    .to_string();
                total_bytes += output_bytes;
                outputs.push(PdfOperationOutput {
                    output_name,
                    output_path: final_path,
                    output_bytes,
                    page_count: 1,
                    warnings: warnings.clone(),
                });
                on_progress((idx + 1) as u32, total_steps);
            }

            Ok(PdfMultiOutput {
                outputs,
                total_bytes,
                warnings,
            })
        }
    }
}

/// Reorders and/or deletes pages from a PDF according to `options.page_order` (1-based page numbers).
/// Preserves selectable/searchable text and never overwrites the original file.
pub fn reorder_pdf<F>(
    source: &Path,
    options: &PdfReorderOptions,
    job_id: &str,
    cancel_flag: &AtomicBool,
    mut on_progress: F,
) -> Result<PdfOperationOutput, PdfEngineError>
where
    F: FnMut(u32, u32),
{
    check_cancelled(cancel_flag)?;
    if !source.exists() {
        return Err(PdfEngineError::SourceNotFound(source.display().to_string()));
    }
    if options.page_order.is_empty() {
        return Err(PdfEngineError::InvalidInput(
            "Page order cannot be empty".to_string(),
        ));
    }

    let output_dir = PathBuf::from(&options.output_dir);
    validate_output_dir(&output_dir).map_err(|e| PdfEngineError::OutputDir(e.to_string()))?;

    let source_doc = load_pdf_document(source)?;
    if is_document_encrypted(&source_doc) {
        return Err(PdfEngineError::Encrypted(source.display().to_string()));
    }

    let total_source_pages = source_doc.get_pages().len() as u32;
    for &p in &options.page_order {
        if p == 0 || p > total_source_pages {
            return Err(PdfEngineError::InvalidPageRange(format!(
                "Page {} is out of bounds (1..={})",
                p, total_source_pages
            )));
        }
    }

    let mut warnings = Vec::new();
    collect_feature_warnings(&source_doc, &mut warnings);

    let mut reordered = build_reordered_document(&source_doc, &options.page_order, cancel_flag)?;
    let expected_pages = options.page_order.len() as u32;
    on_progress(expected_pages, expected_pages);

    let stem = options
        .output_name
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim_end_matches(".pdf").to_string())
        .unwrap_or_else(|| {
            let src_stem = source
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("document");
            format!("{}_reordered", src_stem)
        });

    let temp_path = temp_output_path(&output_dir, job_id, "pdf");
    let final_path = resolve_non_colliding_path(&output_dir, &stem, "pdf");

    save_validate_and_rename(
        &mut reordered,
        &temp_path,
        &final_path,
        expected_pages,
        cancel_flag,
    )?;

    let output_bytes = fs::metadata(&final_path)?.len();
    let output_name = final_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("reordered.pdf")
        .to_string();

    Ok(PdfOperationOutput {
        output_name,
        output_path: final_path,
        output_bytes,
        page_count: expected_pages,
        warnings,
    })
}

fn check_cancelled(cancel_flag: &AtomicBool) -> Result<(), PdfEngineError> {
    if cancel_flag.load(Ordering::Relaxed) {
        Err(PdfEngineError::Cancelled)
    } else {
        Ok(())
    }
}

fn load_pdf_document(path: &Path) -> Result<Document, PdfEngineError> {
    Document::load(path).map_err(|e| PdfEngineError::Decode(e.to_string()))
}

fn is_document_encrypted(doc: &Document) -> bool {
    doc.is_encrypted() || doc.trailer.get(b"Encrypt").is_ok()
}

struct DetectedFeatures {
    has_signature: bool,
    has_forms: bool,
    has_hyperlinks: bool,
    has_outlines: bool,
    has_transparency: bool,
    has_embedded_fonts: bool,
}

fn detect_document_features(doc: &Document) -> DetectedFeatures {
    let mut has_signature = false;
    let mut has_forms = false;
    let mut has_hyperlinks = false;
    let mut has_outlines = false;
    let mut has_transparency = false;
    let mut has_embedded_fonts = false;

    if let Ok(catalog) = doc.catalog() {
        if catalog.get(b"AcroForm").is_ok() {
            has_forms = true;
            if let Ok(acro_ref) = catalog.get(b"AcroForm") {
                if let Ok(acro_dict) = resolve_dict(doc, acro_ref) {
                    if let Ok(Object::Integer(flags)) = acro_dict.get(b"SigFlags") {
                        if *flags > 0 {
                            has_signature = true;
                        }
                    }
                }
            }
        }
        if catalog.get(b"Outlines").is_ok() {
            has_outlines = true;
        }
    }

    for obj in doc.objects.values() {
        let dict = match obj {
            Object::Dictionary(d) => Some(d),
            Object::Stream(s) => Some(&s.dict),
            _ => None,
        };
        if let Some(dict) = dict {
            if let Ok(Object::Name(t)) = dict.get(b"Type") {
                if t.as_slice() == b"Sig" {
                    has_signature = true;
                }
            }
            if let Ok(Object::Name(ft)) = dict.get(b"FT") {
                if ft.as_slice() == b"Sig" {
                    has_signature = true;
                }
            }
            if dict.get(b"ByteRange").is_ok() {
                has_signature = true;
            }
            if let Ok(Object::Name(sub)) = dict.get(b"Subtype") {
                if sub.as_slice() == b"Link" {
                    has_hyperlinks = true;
                } else if sub.as_slice() == b"Widget" {
                    has_forms = true;
                }
            }
            if dict.get(b"URI").is_ok() {
                has_hyperlinks = true;
            }
            // Transparency indicators: SMask, non-opaque CA/ca, non-Normal Blend Mode, or Transparency Group.
            if let Ok(smask) = dict.get(b"SMask") {
                if !matches!(smask, Object::Name(n) if n.as_slice() == b"None") {
                    has_transparency = true;
                }
            }
            if let Ok(ca) = dict.get(b"CA") {
                if obj_to_f64(ca).is_some_and(|v| v < 0.999) {
                    has_transparency = true;
                }
            }
            if let Ok(ca) = dict.get(b"ca") {
                if obj_to_f64(ca).is_some_and(|v| v < 0.999) {
                    has_transparency = true;
                }
            }
            if let Ok(Object::Name(bm)) = dict.get(b"BM") {
                if bm.as_slice() != b"Normal" && bm.as_slice() != b"Compatible" {
                    has_transparency = true;
                }
            }
            if let Ok(Object::Name(s)) = dict.get(b"S") {
                if s.as_slice() == b"Transparency" {
                    has_transparency = true;
                }
            }
            // Embedded font streams
            if dict.get(b"FontFile").is_ok()
                || dict.get(b"FontFile2").is_ok()
                || dict.get(b"FontFile3").is_ok()
            {
                has_embedded_fonts = true;
            }
        }
    }

    DetectedFeatures {
        has_signature,
        has_forms,
        has_hyperlinks,
        has_outlines,
        has_transparency,
        has_embedded_fonts,
    }
}

fn collect_feature_warnings(doc: &Document, warnings: &mut Vec<String>) {
    let f = detect_document_features(doc);
    let mut push_unique = |msg: &str| {
        if !warnings.iter().any(|w| w == msg) {
            warnings.push(msg.to_string());
        }
    };
    if f.has_signature {
        push_unique("Tanda tangan digital terdeteksi; modifikasi PDF dapat membatalkan validitas tanda tangan.");
    }
    if f.has_forms {
        push_unique("Formulir interaktif (AcroForm) terdeteksi; sebagian field berpotensi tidak terbawa penuh.");
    }
    if f.has_hyperlinks {
        push_unique("Tautan (hyperlink) terdeteksi; sebagian tautan internal berpotensi berubah.");
    }
}

fn resolve_dict<'a>(doc: &'a Document, obj: &'a Object) -> Result<&'a lopdf::Dictionary, ()> {
    match obj {
        Object::Dictionary(d) => Ok(d),
        Object::Reference(id) => doc.get_object(*id).and_then(|o| o.as_dict()).map_err(|_| ()),
        _ => Err(()),
    }
}

fn resolve_page_media_box(doc: &Document, page_id: ObjectId) -> Option<(f64, f64)> {
    let mut current_id = Some(page_id);
    let mut depth = 0;
    while let Some(id) = current_id {
        if depth > 16 {
            break;
        }
        depth += 1;
        let dict = doc.get_object(id).ok()?.as_dict().ok()?;
        if let Ok(mb) = dict.get(b"MediaBox") {
            let arr = match mb {
                Object::Array(a) => Some(a),
                Object::Reference(r) => doc.get_object(*r).ok().and_then(|o| o.as_array().ok()),
                _ => None,
            };
            if let Some(a) = arr {
                if a.len() == 4 {
                    let x0 = obj_to_f64(&a[0])?;
                    let y0 = obj_to_f64(&a[1])?;
                    let x1 = obj_to_f64(&a[2])?;
                    let y1 = obj_to_f64(&a[3])?;
                    return Some(((x1 - x0).abs(), (y1 - y0).abs()));
                }
            }
        }
        current_id = dict
            .get(b"Parent")
            .ok()
            .and_then(|o| o.as_reference().ok());
    }
    None
}

fn obj_to_f64(obj: &Object) -> Option<f64> {
    match obj {
        Object::Integer(i) => Some(*i as f64),
        Object::Real(f) => Some(*f as f64),
        _ => None,
    }
}

/// Copies inherited `/MediaBox` and `/Resources` from ancestor `/Pages` nodes directly onto `page_id`
/// so re-parenting the page into a new `/Pages` tree preserves fonts, text, and geometry.
fn materialize_inherited_page_attrs(doc: &mut Document, page_id: ObjectId) {
    let inherited_media_box = find_inherited_attr(doc, page_id, b"MediaBox");
    let inherited_resources = find_inherited_attr(doc, page_id, b"Resources");

    if let Ok(Object::Dictionary(dict)) = doc.get_object_mut(page_id) {
        if dict.get(b"MediaBox").is_err() {
            if let Some(mb) = inherited_media_box {
                dict.set("MediaBox", mb);
            }
        }
        if dict.get(b"Resources").is_err() {
            if let Some(res) = inherited_resources {
                dict.set("Resources", res);
            }
        }
    }
}

fn find_inherited_attr(doc: &Document, start_id: ObjectId, key: &[u8]) -> Option<Object> {
    let mut current_id = Some(start_id);
    let mut depth = 0;
    while let Some(id) = current_id {
        if depth > 16 {
            break;
        }
        depth += 1;
        let dict = doc.get_object(id).ok()?.as_dict().ok()?;
        if let Ok(val) = dict.get(key) {
            return Some(val.clone());
        }
        current_id = dict
            .get(b"Parent")
            .ok()
            .and_then(|o| o.as_reference().ok());
    }
    None
}

/// Builds a new `Document` containing the specified 1-based `page_order` from `source_doc`.
/// Preserves all page content streams, fonts, and searchable text.
fn build_reordered_document(
    source_doc: &Document,
    page_order: &[u32],
    cancel_flag: &AtomicBool,
) -> Result<Document, PdfEngineError> {
    let mut doc = source_doc.clone();
    let page_map: BTreeMap<u32, ObjectId> = doc.get_pages();

    let mut ordered_ids: Vec<ObjectId> = Vec::with_capacity(page_order.len());
    for &page_num in page_order {
        check_cancelled(cancel_flag)?;
        let &pid = page_map.get(&page_num).ok_or_else(|| {
            PdfEngineError::InvalidPageRange(format!("Page {} not found in document", page_num))
        })?;
        materialize_inherited_page_attrs(&mut doc, pid);
        ordered_ids.push(pid);
    }

    let pages_id = doc.new_object_id();
    let kids: Vec<Object> = ordered_ids.iter().map(|&id| Object::Reference(id)).collect();
    for &pid in &ordered_ids {
        if let Ok(Object::Dictionary(dict)) = doc.get_object_mut(pid) {
            dict.set("Parent", Object::Reference(pages_id));
        }
    }

    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Count" => ordered_ids.len() as i64,
            "Kids" => kids,
        }),
    );

    let catalog_id = doc.new_object_id();
    doc.objects.insert(
        catalog_id,
        Object::Dictionary(dictionary! {
            "Type" => "Catalog",
            "Pages" => Object::Reference(pages_id),
        }),
    );
    doc.trailer.set("Root", Object::Reference(catalog_id));
    doc.prune_objects();

    Ok(doc)
}

fn save_validate_and_rename(
    doc: &mut Document,
    temp_path: &Path,
    final_path: &Path,
    expected_pages: u32,
    cancel_flag: &AtomicBool,
) -> Result<(), PdfEngineError> {
    if cancel_flag.load(Ordering::Relaxed) {
        cleanup_temp_file(temp_path);
        return Err(PdfEngineError::Cancelled);
    }

    if let Err(err) = doc.save(temp_path) {
        cleanup_temp_file(temp_path);
        return Err(PdfEngineError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            err.to_string(),
        )));
    }

    if cancel_flag.load(Ordering::Relaxed) {
        cleanup_temp_file(temp_path);
        return Err(PdfEngineError::Cancelled);
    }

    // Validate output by re-loading with lopdf and verifying page count.
    let validated = match Document::load(temp_path) {
        Ok(d) => d,
        Err(err) => {
            cleanup_temp_file(temp_path);
            return Err(PdfEngineError::Validation(format!(
                "Generated PDF failed validation: {}",
                err
            )));
        }
    };

    let actual_pages = validated.get_pages().len() as u32;
    if actual_pages != expected_pages {
        cleanup_temp_file(temp_path);
        return Err(PdfEngineError::Validation(format!(
            "Page count mismatch: expected {}, got {}",
            expected_pages, actual_pages
        )));
    }

    if let Err(err) = fs::rename(temp_path, final_path) {
        cleanup_temp_file(temp_path);
        return Err(PdfEngineError::Io(err));
    }

    Ok(())
}

// ============================================================================
// Milestone 4.2: Images-to-PDF, Rotate 90/180/270, PDF-to-Images & Thumbnails
// ============================================================================

/// Maximum total pixels rendered for a single PDF page export (~64 MiB RGBA).
pub const MAX_RENDER_PIXELS: u64 = 16_000_000;
/// Maximum single dimension (width or height) in pixels for PDF-to-Images export.
pub const MAX_RENDER_DIMENSION_PX: u32 = 4096;
/// Thumbnail width bounds in pixels.
pub const MIN_THUMBNAIL_WIDTH_PX: u32 = 64;
pub const MAX_THUMBNAIL_WIDTH_PX: u32 = 640;
/// Maximum total pixels for a single thumbnail render.
pub const MAX_THUMBNAIL_PIXELS: u64 = 640 * 640;
/// Bounded in-memory thumbnail cache limits.
pub const MAX_THUMBNAIL_CACHE_ENTRIES: usize = 64;
pub const MAX_THUMBNAIL_CACHE_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PdfPageSize {
    Auto,
    A4,
    Letter,
}

impl Default for PdfPageSize {
    fn default() -> Self {
        Self::Auto
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PdfPageOrientation {
    Auto,
    Portrait,
    Landscape,
}

impl Default for PdfPageOrientation {
    fn default() -> Self {
        Self::Auto
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImagesToPdfOptions {
    #[serde(default)]
    pub page_size: PdfPageSize,
    #[serde(default)]
    pub orientation: PdfPageOrientation,
    /// Page margin in PDF points (1 inch = 72 pt).
    #[serde(default)]
    pub margin_pt: f64,
    pub output_dir: String,
    pub output_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfRotateOptions {
    /// Clockwise rotation angle in degrees: must be 90, 180, or 270.
    pub angle: i32,
    /// Optional 1-based page range expression (e.g. `"1-3, 5"`). When `None` or empty, rotates all pages.
    pub page_ranges: Option<String>,
    pub output_dir: String,
    pub output_name: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PdfImageFormat {
    Png,
    Jpeg,
    Webp,
}

impl PdfImageFormat {
    fn extension(self) -> &'static str {
        match self {
            PdfImageFormat::Png => "png",
            PdfImageFormat::Jpeg => "jpg",
            PdfImageFormat::Webp => "webp",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfToImagesOptions {
    pub format: PdfImageFormat,
    /// Target DPI (clamped to 36..=600). Typical presets: 72, 150, 300.
    pub dpi: u32,
    /// Compression quality for JPEG/WebP (1..=100).
    pub quality: u8,
    /// Optional 1-based page range expression. When `None` or empty, exports all pages.
    pub page_ranges: Option<String>,
    pub output_dir: String,
    pub output_prefix: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfImagePageOutput {
    pub page: u32,
    pub output_name: String,
    pub output_path: PathBuf,
    pub output_bytes: u64,
    pub width_px: u32,
    pub height_px: u32,
    pub was_downscaled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfToImagesOutput {
    pub outputs: Vec<PdfImagePageOutput>,
    pub total_bytes: u64,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfThumbnailOutput {
    pub page: u32,
    pub width_px: u32,
    pub height_px: u32,
    pub mime_type: String,
    pub bytes: Vec<u8>,
    pub cache_hit: bool,
}

/// Converts one or more PNG/JPEG/WebP images into a single PDF document using `lopdf` (pure Rust).
/// Supports page size (`Auto`, `A4`, `Letter`), orientation (`Auto`, `Portrait`, `Landscape`), and margin in points.
pub fn images_to_pdf<F>(
    sources: &[PathBuf],
    options: &ImagesToPdfOptions,
    job_id: &str,
    cancel_flag: &AtomicBool,
    mut on_progress: F,
) -> Result<PdfOperationOutput, PdfEngineError>
where
    F: FnMut(u32, u32),
{
    check_cancelled(cancel_flag)?;
    if sources.is_empty() {
        return Err(PdfEngineError::InvalidInput(
            "Images-to-PDF requires at least 1 image file".to_string(),
        ));
    }
    if !options.margin_pt.is_finite() || options.margin_pt < 0.0 {
        return Err(PdfEngineError::InvalidInput(
            "Margin must be a non-negative finite number".to_string(),
        ));
    }

    let output_dir = PathBuf::from(&options.output_dir);
    validate_output_dir(&output_dir).map_err(|e| PdfEngineError::OutputDir(e.to_string()))?;

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let mut page_ids: Vec<ObjectId> = Vec::with_capacity(sources.len());
    let total_images = sources.len() as u32;
    let margin = options.margin_pt;

    for (idx, source) in sources.iter().enumerate() {
        check_cancelled(cancel_flag)?;
        if !source.exists() {
            return Err(PdfEngineError::SourceNotFound(source.display().to_string()));
        }

        let dyn_img = image::open(source).map_err(|e| {
            PdfEngineError::Decode(format!("Failed to decode image '{}': {}", source.display(), e))
        })?;
        let (img_w, img_h) = dyn_img.dimensions();
        if img_w == 0 || img_h == 0 {
            return Err(PdfEngineError::Decode(format!(
                "Image '{}' has zero dimensions",
                source.display()
            )));
        }

        let rgb_img = flatten_to_white_rgb(&dyn_img);
        let mut jpeg_bytes = Vec::new();
        {
            let mut encoder = JpegEncoder::new_with_quality(&mut jpeg_bytes, 90);
            encoder
                .encode(
                    rgb_img.as_raw(),
                    img_w,
                    img_h,
                    image::ExtendedColorType::Rgb8,
                )
                .map_err(|e| {
                    PdfEngineError::Decode(format!(
                        "Failed to encode image '{}' for PDF: {}",
                        source.display(),
                        e
                    ))
                })?;
        }

        let (page_w, page_h) =
            resolve_image_page_dimensions(img_w, img_h, options.page_size, options.orientation, margin);
        let avail_w = page_w - 2.0 * margin;
        let avail_h = page_h - 2.0 * margin;
        if avail_w <= 1.0 || avail_h <= 1.0 {
            return Err(PdfEngineError::InvalidInput(format!(
                "Margin ({:.1} pt) is too large for page size ({:.1} x {:.1} pt)",
                margin, page_w, page_h
            )));
        }

        let scale = (avail_w / img_w as f64).min(avail_h / img_h as f64);
        let draw_w = img_w as f64 * scale;
        let draw_h = img_h as f64 * scale;
        let offset_x = margin + (avail_w - draw_w) / 2.0;
        let offset_y = margin + (avail_h - draw_h) / 2.0;

        let image_stream = Stream::new(
            dictionary! {
                "Type" => "XObject",
                "Subtype" => "Image",
                "Width" => img_w as i64,
                "Height" => img_h as i64,
                "ColorSpace" => "DeviceRGB",
                "BitsPerComponent" => 8i64,
                "Filter" => "DCTDecode",
                "Length" => jpeg_bytes.len() as i64,
            },
            jpeg_bytes,
        );
        let image_id = doc.add_object(Object::Stream(image_stream));

        let content_ops = format!(
            "q {:.2} 0 0 {:.2} {:.2} {:.2} cm /Im0 Do Q",
            draw_w, draw_h, offset_x, offset_y
        );
        let content_stream = Stream::new(dictionary! {}, content_ops.into_bytes());
        let content_id = doc.add_object(Object::Stream(content_stream));

        let resources_dict = dictionary! {
            "XObject" => dictionary! {
                "Im0" => Object::Reference(image_id),
            },
        };

        let page_id = doc.add_object(Object::Dictionary(dictionary! {
            "Type" => "Page",
            "Parent" => Object::Reference(pages_id),
            "MediaBox" => vec![
                Object::Real(0.0),
                Object::Real(0.0),
                Object::Real(page_w as f32),
                Object::Real(page_h as f32),
            ],
            "Resources" => Object::Dictionary(resources_dict),
            "Contents" => Object::Reference(content_id),
        }));
        page_ids.push(page_id);
        on_progress((idx + 1) as u32, total_images);
    }

    let kids: Vec<Object> = page_ids.iter().map(|&id| Object::Reference(id)).collect();
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Count" => page_ids.len() as i64,
            "Kids" => kids,
        }),
    );

    let catalog_id = doc.add_object(Object::Dictionary(dictionary! {
        "Type" => "Catalog",
        "Pages" => Object::Reference(pages_id),
    }));
    doc.trailer.set("Root", Object::Reference(catalog_id));

    let stem = options
        .output_name
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim_end_matches(".pdf").to_string())
        .unwrap_or_else(|| {
            let first_stem = sources[0]
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("images");
            format!("{}_to_pdf", first_stem)
        });

    let temp_path = temp_output_path(&output_dir, job_id, "pdf");
    let final_path = resolve_non_colliding_path(&output_dir, &stem, "pdf");

    save_validate_and_rename(&mut doc, &temp_path, &final_path, total_images, cancel_flag)?;
    let output_bytes = fs::metadata(&final_path)?.len();
    let output_name = final_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("images.pdf")
        .to_string();

    Ok(PdfOperationOutput {
        output_name,
        output_path: final_path,
        output_bytes,
        page_count: total_images,
        warnings: Vec::new(),
    })
}

/// Rotates selected (or all) pages in a PDF by 90, 180, or 270 degrees clockwise directly via
/// the `/Rotate` page dictionary entry in `lopdf` — without rasterization, preserving searchable text and vectors.
pub fn rotate_pdf<F>(
    source: &Path,
    options: &PdfRotateOptions,
    job_id: &str,
    cancel_flag: &AtomicBool,
    mut on_progress: F,
) -> Result<PdfOperationOutput, PdfEngineError>
where
    F: FnMut(u32, u32),
{
    check_cancelled(cancel_flag)?;
    if !matches!(options.angle, 90 | 180 | 270) {
        return Err(PdfEngineError::InvalidInput(format!(
            "Rotation angle must be 90, 180, or 270 degrees (got {})",
            options.angle
        )));
    }
    if !source.exists() {
        return Err(PdfEngineError::SourceNotFound(source.display().to_string()));
    }

    let output_dir = PathBuf::from(&options.output_dir);
    validate_output_dir(&output_dir).map_err(|e| PdfEngineError::OutputDir(e.to_string()))?;

    let mut doc = load_pdf_document(source)?;
    if is_document_encrypted(&doc) {
        return Err(PdfEngineError::Encrypted(source.display().to_string()));
    }

    let page_map = doc.get_pages();
    let total_pages = page_map.len() as u32;
    if total_pages == 0 {
        return Err(PdfEngineError::Decode(format!(
            "PDF has 0 pages: {}",
            source.display()
        )));
    }

    let mut warnings = Vec::new();
    collect_feature_warnings(&doc, &mut warnings);

    let target_pages: Vec<u32> = match options.page_ranges.as_deref() {
        Some(spec) if !spec.trim().is_empty() => parse_page_ranges(spec, total_pages)?,
        _ => (1..=total_pages).collect(),
    };

    let total_targets = target_pages.len() as u32;
    for (idx, &page_num) in target_pages.iter().enumerate() {
        check_cancelled(cancel_flag)?;
        let &pid = page_map.get(&page_num).ok_or_else(|| {
            PdfEngineError::InvalidPageRange(format!("Page {} not found in document", page_num))
        })?;

        let current_rot = find_inherited_attr(&doc, pid, b"Rotate")
            .and_then(|obj| match obj {
                Object::Integer(v) => Some(v as i32),
                _ => None,
            })
            .unwrap_or(0);
        let new_rot = (current_rot + options.angle).rem_euclid(360);

        if let Ok(Object::Dictionary(dict)) = doc.get_object_mut(pid) {
            dict.set("Rotate", Object::Integer(new_rot as i64));
        }

        on_progress((idx + 1) as u32, total_targets);
    }

    let stem = options
        .output_name
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim_end_matches(".pdf").to_string())
        .unwrap_or_else(|| {
            let src_stem = source
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("document");
            format!("{}_rotated_{}", src_stem, options.angle)
        });

    let temp_path = temp_output_path(&output_dir, job_id, "pdf");
    let final_path = resolve_non_colliding_path(&output_dir, &stem, "pdf");

    save_validate_and_rename(&mut doc, &temp_path, &final_path, total_pages, cancel_flag)?;
    let output_bytes = fs::metadata(&final_path)?.len();
    let output_name = final_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("rotated.pdf")
        .to_string();

    Ok(PdfOperationOutput {
        output_name,
        output_path: final_path,
        output_bytes,
        page_count: total_pages,
        warnings,
    })
}

/// Computes target pixel dimensions for a PDF page at `dpi`, bounded by `max_dim` and `max_pixels`
/// to prevent excessive RAM usage on oversized pages. Returns `(width_px, height_px, was_clamped)`.
pub fn compute_bounded_render_size(
    width_pt: f64,
    height_pt: f64,
    dpi: u32,
    max_dim: u32,
    max_pixels: u64,
) -> (u32, u32, bool) {
    let safe_w_pt = if width_pt.is_finite() && width_pt > 1.0 {
        width_pt
    } else {
        612.0
    };
    let safe_h_pt = if height_pt.is_finite() && height_pt > 1.0 {
        height_pt
    } else {
        792.0
    };
    let scale = (dpi.clamp(36, 600) as f64) / 72.0;
    let mut w = (safe_w_pt * scale).round().max(1.0);
    let mut h = (safe_h_pt * scale).round().max(1.0);
    let mut was_clamped = false;

    let max_d = max_dim.max(1) as f64;
    if w > max_d || h > max_d {
        let factor = (max_d / w).min(max_d / h);
        w = (w * factor).floor().max(1.0);
        h = (h * factor).floor().max(1.0);
        was_clamped = true;
    }

    let max_px = max_pixels.max(1) as f64;
    if w * h > max_px {
        let factor = (max_px / (w * h)).sqrt();
        w = (w * factor).floor().max(1.0);
        h = (h * factor).floor().max(1.0);
        was_clamped = true;
    }

    (w as u32, h as u32, was_clamped)
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ThumbnailCacheKey {
    path: String,
    file_size: u64,
    modified_secs: u64,
    page_number: u32,
    max_width_px: u32,
}

#[derive(Debug, Clone)]
struct CachedThumbnail {
    width_px: u32,
    height_px: u32,
    bytes: Vec<u8>,
}

struct BoundedThumbnailCache {
    entries: VecDeque<(ThumbnailCacheKey, CachedThumbnail)>,
    total_bytes: usize,
    max_entries: usize,
    max_bytes: usize,
}

impl BoundedThumbnailCache {
    fn new(max_entries: usize, max_bytes: usize) -> Self {
        Self {
            entries: VecDeque::new(),
            total_bytes: 0,
            max_entries,
            max_bytes,
        }
    }

    fn get(&mut self, key: &ThumbnailCacheKey) -> Option<CachedThumbnail> {
        if let Some(pos) = self.entries.iter().position(|(k, _)| k == key) {
            if let Some(item) = self.entries.remove(pos) {
                let cloned = item.1.clone();
                self.entries.push_back(item);
                return Some(cloned);
            }
        }
        None
    }

    fn insert(&mut self, key: ThumbnailCacheKey, value: CachedThumbnail) {
        let item_bytes = value.bytes.len();
        if item_bytes > self.max_bytes {
            return;
        }
        if let Some(pos) = self.entries.iter().position(|(k, _)| k == &key) {
            if let Some((_, old)) = self.entries.remove(pos) {
                self.total_bytes = self.total_bytes.saturating_sub(old.bytes.len());
            }
        }
        while self.entries.len() >= self.max_entries
            || self.total_bytes + item_bytes > self.max_bytes
        {
            if let Some((_, evicted)) = self.entries.pop_front() {
                self.total_bytes = self.total_bytes.saturating_sub(evicted.bytes.len());
            } else {
                break;
            }
        }
        self.total_bytes += item_bytes;
        self.entries.push_back((key, value));
    }

    fn clear(&mut self) {
        self.entries.clear();
        self.total_bytes = 0;
    }
}

static THUMBNAIL_CACHE: OnceLock<Mutex<BoundedThumbnailCache>> = OnceLock::new();

fn thumbnail_cache() -> &'static Mutex<BoundedThumbnailCache> {
    THUMBNAIL_CACHE.get_or_init(|| {
        Mutex::new(BoundedThumbnailCache::new(
            MAX_THUMBNAIL_CACHE_ENTRIES,
            MAX_THUMBNAIL_CACHE_BYTES,
        ))
    })
}

/// Clears the bounded in-memory PDF thumbnail cache.
pub fn clear_pdf_thumbnail_cache() {
    if let Ok(mut guard) = thumbnail_cache().lock() {
        guard.clear();
    }
}

/// Returns `(entry_count, total_bytes)` currently held in the bounded PDF thumbnail cache.
pub fn pdf_thumbnail_cache_stats() -> (usize, usize) {
    if let Ok(guard) = thumbnail_cache().lock() {
        (guard.entries.len(), guard.total_bytes)
    } else {
        (0, 0)
    }
}

/// Renders a single PDF page thumbnail lazily using `pdfium-render` with bounded RAM pixel limits
/// and a bounded in-memory LRU cache. Never renders all pages at once.
/// Returns `PdfEngineError::PdfiumUnavailable` with a clear message if `pdfium.dll` is absent.
pub fn render_pdf_thumbnail(
    source: &Path,
    page_number: u32,
    max_width_px: u32,
) -> Result<PdfThumbnailOutput, PdfEngineError> {
    if !source.exists() {
        return Err(PdfEngineError::SourceNotFound(source.display().to_string()));
    }
    if page_number == 0 {
        return Err(PdfEngineError::InvalidPageRange(
            "Page numbers start at 1".to_string(),
        ));
    }

    let clamped_width = max_width_px.clamp(MIN_THUMBNAIL_WIDTH_PX, MAX_THUMBNAIL_WIDTH_PX);
    let meta = fs::metadata(source)?;
    let modified_secs = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let canonical = source
        .canonicalize()
        .unwrap_or_else(|_| source.to_path_buf())
        .display()
        .to_string();

    let cache_key = ThumbnailCacheKey {
        path: canonical,
        file_size: meta.len(),
        modified_secs,
        page_number,
        max_width_px: clamped_width,
    };

    if let Ok(mut guard) = thumbnail_cache().lock() {
        if let Some(hit) = guard.get(&cache_key) {
            return Ok(PdfThumbnailOutput {
                page: page_number,
                width_px: hit.width_px,
                height_px: hit.height_px,
                mime_type: "image/png".to_string(),
                bytes: hit.bytes,
                cache_hit: true,
            });
        }
    }

    let pdfium = bind_pdfium_lazy()?;
    let document = pdfium
        .load_pdf_from_file(source, None)
        .map_err(|e| PdfEngineError::Decode(format!("PDFium failed to open PDF: {}", e)))?;

    let page_index = u16::try_from(page_number - 1).map_err(|_| {
        PdfEngineError::InvalidPageRange(format!("Page {} exceeds PDFium page index limit", page_number))
    })?;
    let page = document.pages().get(page_index).map_err(|e| {
        PdfEngineError::InvalidPageRange(format!("Page {} not accessible: {}", page_number, e))
    })?;

    let w_pt = page.width().value as f64;
    let h_pt = page.height().value as f64;
    let target_dpi = ((clamped_width as f64 / w_pt.max(1.0)) * 72.0).round() as u32;
    let (render_w, render_h, _) = compute_bounded_render_size(
        w_pt,
        h_pt,
        target_dpi.clamp(36, 300),
        clamped_width,
        MAX_THUMBNAIL_PIXELS,
    );

    let config = PdfRenderConfig::new()
        .set_target_width(render_w as i32)
        .set_maximum_height(render_h as i32);

    let bitmap = page
        .render_with_config(&config)
        .map_err(|e| PdfEngineError::Decode(format!("PDFium failed to render thumbnail: {}", e)))?;
    let dyn_img = bitmap.as_image();
    let actual_w = dyn_img.width();
    let actual_h = dyn_img.height();

    let mut png_bytes = Vec::new();
    dyn_img
        .write_to(&mut Cursor::new(&mut png_bytes), ImageFormat::Png)
        .map_err(|e| PdfEngineError::Decode(format!("Failed to encode thumbnail PNG: {}", e)))?;

    if let Ok(mut guard) = thumbnail_cache().lock() {
        guard.insert(
            cache_key,
            CachedThumbnail {
                width_px: actual_w,
                height_px: actual_h,
                bytes: png_bytes.clone(),
            },
        );
    }

    Ok(PdfThumbnailOutput {
        page: page_number,
        width_px: actual_w,
        height_px: actual_h,
        mime_type: "image/png".to_string(),
        bytes: png_bytes,
        cache_hit: false,
    })
}

/// Exports selected (or all) PDF pages to PNG, JPEG, or WebP images using `pdfium-render`.
/// Renders lazily one page at a time with strict pixel/RAM bounds and clean cancellation.
/// Returns `PdfEngineError::PdfiumUnavailable` with a clear message if `pdfium.dll` is absent.
pub fn pdf_to_images<F>(
    source: &Path,
    options: &PdfToImagesOptions,
    job_id: &str,
    cancel_flag: &AtomicBool,
    mut on_progress: F,
) -> Result<PdfToImagesOutput, PdfEngineError>
where
    F: FnMut(u32, u32),
{
    check_cancelled(cancel_flag)?;
    if !source.exists() {
        return Err(PdfEngineError::SourceNotFound(source.display().to_string()));
    }

    let output_dir = PathBuf::from(&options.output_dir);
    validate_output_dir(&output_dir).map_err(|e| PdfEngineError::OutputDir(e.to_string()))?;

    // Inspect with lopdf first so corrupt/encrypted PDFs fail fast with consistent error codes.
    let inspected = inspect_pdf(source)?;
    if inspected.is_encrypted {
        return Err(PdfEngineError::Encrypted(source.display().to_string()));
    }
    if inspected.page_count == 0 {
        return Err(PdfEngineError::Decode(format!(
            "PDF has 0 pages: {}",
            source.display()
        )));
    }

    let target_pages: Vec<u32> = match options.page_ranges.as_deref() {
        Some(spec) if !spec.trim().is_empty() => parse_page_ranges(spec, inspected.page_count)?,
        _ => (1..=inspected.page_count).collect(),
    };

    let pdfium = bind_pdfium_lazy()?;
    let document = pdfium
        .load_pdf_from_file(source, None)
        .map_err(|e| PdfEngineError::Decode(format!("PDFium failed to open PDF: {}", e)))?;

    let base_stem = options
        .output_prefix
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| {
            source
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("page")
        })
        .to_string();

    let dpi = options.dpi.clamp(36, 600);
    let quality = options.quality.clamp(1, 100);
    let ext = options.format.extension();
    let total_targets = target_pages.len() as u32;

    let mut outputs = Vec::with_capacity(target_pages.len());
    let mut total_bytes = 0u64;
    let mut warnings = Vec::new();
    let mut downscale_warned = false;

    for (idx, &page_num) in target_pages.iter().enumerate() {
        check_cancelled(cancel_flag)?;
        let page_index = u16::try_from(page_num - 1).map_err(|_| {
            PdfEngineError::InvalidPageRange(format!("Page {} exceeds PDFium page index limit", page_num))
        })?;

        let page = document.pages().get(page_index).map_err(|e| {
            PdfEngineError::InvalidPageRange(format!("Page {} not accessible: {}", page_num, e))
        })?;

        let w_pt = page.width().value as f64;
        let h_pt = page.height().value as f64;
        let (render_w, render_h, was_downscaled) =
            compute_bounded_render_size(w_pt, h_pt, dpi, MAX_RENDER_DIMENSION_PX, MAX_RENDER_PIXELS);

        if was_downscaled && !downscale_warned {
            warnings.push(format!(
                "Sebagian halaman di-downscale otomatis agar tidak melebihi batas RAM render ({} px / {} MP).",
                MAX_RENDER_DIMENSION_PX,
                MAX_RENDER_PIXELS / 1_000_000
            ));
            downscale_warned = true;
        }

        let config = PdfRenderConfig::new()
            .set_target_width(render_w as i32)
            .set_maximum_height(render_h as i32);

        let bitmap = page
            .render_with_config(&config)
            .map_err(|e| PdfEngineError::Decode(format!("PDFium failed to render page {}: {}", page_num, e)))?;
        let dyn_img = bitmap.as_image();
        let actual_w = dyn_img.width();
        let actual_h = dyn_img.height();

        let step_job_id = format!("{}-img-p{}", job_id, page_num);
        let temp_path = temp_output_path(&output_dir, &step_job_id, ext);
        let stem = format!("{}_page_{:03}", base_stem, page_num);
        let final_path = resolve_non_colliding_path(&output_dir, &stem, ext);

        if let Err(err) = write_rendered_image(&dyn_img, options.format, quality, &temp_path) {
            cleanup_temp_file(&temp_path);
            return Err(err);
        }

        if cancel_flag.load(Ordering::Relaxed) {
            cleanup_temp_file(&temp_path);
            return Err(PdfEngineError::Cancelled);
        }

        // Validate output image before atomic rename.
        if let Err(err) = image::image_dimensions(&temp_path) {
            cleanup_temp_file(&temp_path);
            return Err(PdfEngineError::Validation(format!(
                "Exported image for page {} failed validation: {}",
                page_num, err
            )));
        }

        if let Err(err) = fs::rename(&temp_path, &final_path) {
            cleanup_temp_file(&temp_path);
            return Err(PdfEngineError::Io(err));
        }

        let output_bytes = fs::metadata(&final_path)?.len();
        let output_name = final_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("page.png")
            .to_string();
        total_bytes += output_bytes;
        outputs.push(PdfImagePageOutput {
            page: page_num,
            output_name,
            output_path: final_path,
            output_bytes,
            width_px: actual_w,
            height_px: actual_h,
            was_downscaled,
        });

        on_progress((idx + 1) as u32, total_targets);
    }

    Ok(PdfToImagesOutput {
        outputs,
        total_bytes,
        warnings,
    })
}

fn bind_pdfium_lazy() -> Result<Pdfium, PdfEngineError> {
    let Some(lib_path) = find_pdfium_library() else {
        return Err(PdfEngineError::PdfiumUnavailable(
            "pdfium.dll tidak ditemukan secara lokal (cek PDFIUM_PATH, folder aplikasi, atau PATH). Fitur PDF-to-Images & Thumbnail membutuhkan pdfium.dll, sedangkan fitur non-PDFium (Inspect, Merge, Split, Reorder, Rotate, Images-to-PDF) tetap berjalan penuh.".to_string(),
        ));
    };

    let bindings = Pdfium::bind_to_library(&lib_path).map_err(|e| {
        PdfEngineError::PdfiumUnavailable(format!(
            "Gagal memuat pdfium.dll di '{}': {}. Fitur non-PDFium tetap berjalan penuh.",
            lib_path.display(),
            e
        ))
    })?;
    Ok(Pdfium::new(bindings))
}

fn resolve_image_page_dimensions(
    img_w: u32,
    img_h: u32,
    page_size: PdfPageSize,
    orientation: PdfPageOrientation,
    margin_pt: f64,
) -> (f64, f64) {
    match page_size {
        PdfPageSize::Auto => (img_w as f64 + 2.0 * margin_pt, img_h as f64 + 2.0 * margin_pt),
        PdfPageSize::A4 | PdfPageSize::Letter => {
            let (base_w, base_h) = match page_size {
                PdfPageSize::A4 => (595.28, 841.89),
                PdfPageSize::Letter => (612.0, 792.0),
                PdfPageSize::Auto => unreachable!(),
            };
            let is_landscape = match orientation {
                PdfPageOrientation::Portrait => false,
                PdfPageOrientation::Landscape => true,
                PdfPageOrientation::Auto => img_w > img_h,
            };
            if is_landscape {
                (base_h, base_w)
            } else {
                (base_w, base_h)
            }
        }
    }
}

fn flatten_to_white_rgb(img: &DynamicImage) -> RgbImage {
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut rgb = RgbImage::new(w, h);
    for (x, y, px) in rgba.enumerate_pixels() {
        let a = px[3] as f32 / 255.0;
        let inv = 1.0 - a;
        let r = (px[0] as f32 * a + 255.0 * inv).round().clamp(0.0, 255.0) as u8;
        let g = (px[1] as f32 * a + 255.0 * inv).round().clamp(0.0, 255.0) as u8;
        let b = (px[2] as f32 * a + 255.0 * inv).round().clamp(0.0, 255.0) as u8;
        rgb.put_pixel(x, y, Rgb([r, g, b]));
    }
    rgb
}

fn write_rendered_image(
    img: &DynamicImage,
    format: PdfImageFormat,
    quality: u8,
    dest: &Path,
) -> Result<(), PdfEngineError> {
    match format {
        PdfImageFormat::Png => {
            img.save_with_format(dest, ImageFormat::Png)
                .map_err(|e| PdfEngineError::Decode(format!("Failed to write PNG: {}", e)))?;
        }
        PdfImageFormat::Jpeg => {
            let rgb = flatten_to_white_rgb(img);
            let mut file = fs::File::create(dest)?;
            let mut encoder = JpegEncoder::new_with_quality(&mut file, quality);
            encoder
                .encode(
                    rgb.as_raw(),
                    rgb.width(),
                    rgb.height(),
                    image::ExtendedColorType::Rgb8,
                )
                .map_err(|e| PdfEngineError::Decode(format!("Failed to write JPEG: {}", e)))?;
        }
        PdfImageFormat::Webp => {
            let rgba = img.to_rgba8();
            let encoder = webp::Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height());
            let webp_data = encoder.encode(quality as f32);
            fs::write(dest, &*webp_data)?;
        }
    }
    Ok(())
}

// ============================================================================
// Milestone 4.3: PDF Compression & Document Integrity
// ============================================================================

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PdfCompressionPreset {
    /// High quality: minimal image downsampling (max 2400 px, JPEG q=88) + stream Flate compression + object pruning.
    Low,
    /// Balanced (default): moderate image downsampling (max 1600 px, JPEG q=75) + stream Flate compression + object pruning.
    Balanced,
    /// Smallest size: aggressive image downsampling (max 1024 px, JPEG q=55) + stream Flate compression + object pruning.
    High,
}

impl Default for PdfCompressionPreset {
    fn default() -> Self {
        Self::Balanced
    }
}

impl PdfCompressionPreset {
    fn max_image_dim_px(self) -> u32 {
        match self {
            PdfCompressionPreset::Low => 2400,
            PdfCompressionPreset::Balanced => 1600,
            PdfCompressionPreset::High => 1024,
        }
    }

    fn jpeg_quality(self) -> u8 {
        match self {
            PdfCompressionPreset::Low => 88,
            PdfCompressionPreset::Balanced => 75,
            PdfCompressionPreset::High => 55,
        }
    }

    fn suffix(self) -> &'static str {
        match self {
            PdfCompressionPreset::Low => "compressed_low",
            PdfCompressionPreset::Balanced => "compressed",
            PdfCompressionPreset::High => "compressed_high",
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfCompressOptions {
    #[serde(default)]
    pub preset: PdfCompressionPreset,
    pub output_dir: String,
    pub output_name: Option<String>,
    /// When `true` (default), if the compressed output is larger than or equal to the source file,
    /// JettKit copies the untouched source bytes to the output path instead of bloating the file,
    /// while never overwriting the original source file.
    #[serde(default = "default_true")]
    pub keep_source_if_larger: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfCompressOutput {
    pub output_name: String,
    pub output_path: PathBuf,
    pub original_bytes: u64,
    pub output_bytes: u64,
    pub saved_bytes: i64,
    pub savings_percent: f64,
    pub preset: PdfCompressionPreset,
    pub page_count: u32,
    pub images_optimized: u32,
    pub streams_compressed: u32,
    pub objects_pruned: u32,
    pub kept_source_copy: bool,
    pub warnings: Vec<String>,
}

/// Compresses a PDF document natively without rasterizing pages:
/// - Preserves selectable/searchable text, vector content, and fonts.
/// - Prunes unused/orphaned objects.
/// - Selectively optimizes embedded Image XObjects (RGB/Grayscale without SMask/ImageMask)
///   only when re-encoding actually reduces byte size.
/// - Applies FlateDecode compression to uncompressed streams.
/// - Reports warnings for sensitive document features (digital signatures, forms, hyperlinks,
///   transparency, embedded fonts).
/// - Protects the original file via non-colliding output path, validation, and atomic rename.
pub fn compress_pdf<F>(
    source: &Path,
    options: &PdfCompressOptions,
    job_id: &str,
    cancel_flag: &AtomicBool,
    mut on_progress: F,
) -> Result<PdfCompressOutput, PdfEngineError>
where
    F: FnMut(u32, u32),
{
    check_cancelled(cancel_flag)?;
    if !source.exists() {
        return Err(PdfEngineError::SourceNotFound(source.display().to_string()));
    }

    let output_dir = PathBuf::from(&options.output_dir);
    validate_output_dir(&output_dir).map_err(|e| PdfEngineError::OutputDir(e.to_string()))?;

    let original_bytes = fs::metadata(source)?.len();
    let mut doc = load_pdf_document(source)?;
    if is_document_encrypted(&doc) {
        return Err(PdfEngineError::Encrypted(source.display().to_string()));
    }

    let page_count = doc.get_pages().len() as u32;
    if page_count == 0 {
        return Err(PdfEngineError::Decode(format!(
            "PDF has 0 pages: {}",
            source.display()
        )));
    }

    let features = detect_document_features(&doc);
    let mut warnings = Vec::new();
    collect_compression_warnings(&features, &mut warnings);

    // Step 1: Prune unused/orphaned objects before stream optimization.
    let objects_before = doc.objects.len();
    doc.prune_objects();
    let objects_after_prune = doc.objects.len();
    let objects_pruned = objects_before.saturating_sub(objects_after_prune) as u32;

    check_cancelled(cancel_flag)?;

    // Step 2: Collect stream object IDs so we can report progress and check cancellation cleanly.
    let stream_ids: Vec<ObjectId> = doc
        .objects
        .iter()
        .filter_map(|(&id, obj)| match obj {
            Object::Stream(_) => Some(id),
            _ => None,
        })
        .collect();

    let total_steps = (stream_ids.len() as u32).saturating_add(1).max(1);
    let max_dim = options.preset.max_image_dim_px();
    let jpeg_quality = options.preset.jpeg_quality();

    let mut images_optimized = 0u32;
    let mut streams_compressed = 0u32;

    for (idx, obj_id) in stream_ids.into_iter().enumerate() {
        check_cancelled(cancel_flag)?;

        if let Ok(Object::Stream(stream)) = doc.get_object_mut(obj_id) {
            if is_image_xobject(stream) {
                if try_optimize_image_xobject(stream, max_dim, jpeg_quality) {
                    images_optimized += 1;
                }
            } else if try_compress_generic_stream(stream) {
                streams_compressed += 1;
            }
        }

        on_progress((idx + 1) as u32, total_steps);
    }

    check_cancelled(cancel_flag)?;
    doc.renumber_objects();

    let default_stem = format!(
        "{}_{}",
        source
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("document"),
        options.preset.suffix()
    );
    let stem = options
        .output_name
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim_end_matches(".pdf").trim_end_matches(".PDF"))
        .unwrap_or(&default_stem);

    let final_path = resolve_non_colliding_path(&output_dir, stem, "pdf");
    let temp_path = temp_output_path(&output_dir, job_id, "pdf");

    // Save to temp file and validate structure before checking size guard.
    if let Err(err) = doc.save(&temp_path) {
        cleanup_temp_file(&temp_path);
        return Err(PdfEngineError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            err.to_string(),
        )));
    }

    if cancel_flag.load(Ordering::Relaxed) {
        cleanup_temp_file(&temp_path);
        return Err(PdfEngineError::Cancelled);
    }

    let validated = match Document::load(&temp_path) {
        Ok(d) => d,
        Err(err) => {
            cleanup_temp_file(&temp_path);
            return Err(PdfEngineError::Validation(format!(
                "Compressed PDF failed validation: {}",
                err
            )));
        }
    };
    let actual_pages = validated.get_pages().len() as u32;
    if actual_pages != page_count {
        cleanup_temp_file(&temp_path);
        return Err(PdfEngineError::Validation(format!(
            "Page count mismatch after compression: expected {}, got {}",
            page_count, actual_pages
        )));
    }

    let compressed_bytes = fs::metadata(&temp_path)?.len();
    let mut kept_source_copy = false;

    if options.keep_source_if_larger && compressed_bytes >= original_bytes {
        // Guard: compressed output is not smaller than source. Copy untouched source to temp,
        // then atomic-rename so original is never overwritten and user never gets a bloated file.
        cleanup_temp_file(&temp_path);
        if let Err(err) = fs::copy(source, &temp_path) {
            cleanup_temp_file(&temp_path);
            return Err(PdfEngineError::Io(err));
        }
        kept_source_copy = true;
        warnings.push(format!(
            "Hasil kompresi ({} B) tidak lebih kecil dari file sumber ({} B); file sumber dipertahankan apa adanya agar ukuran tidak membengkak.",
            compressed_bytes, original_bytes
        ));
    }

    if cancel_flag.load(Ordering::Relaxed) {
        cleanup_temp_file(&temp_path);
        return Err(PdfEngineError::Cancelled);
    }

    if let Err(err) = fs::rename(&temp_path, &final_path) {
        cleanup_temp_file(&temp_path);
        return Err(PdfEngineError::Io(err));
    }

    on_progress(total_steps, total_steps);

    let output_bytes = fs::metadata(&final_path)?.len();
    let saved_bytes = original_bytes as i64 - output_bytes as i64;
    let savings_percent = if original_bytes > 0 {
        ((saved_bytes as f64) / (original_bytes as f64)) * 100.0
    } else {
        0.0
    };

    let output_name = final_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("compressed.pdf")
        .to_string();

    Ok(PdfCompressOutput {
        output_name,
        output_path: final_path,
        original_bytes,
        output_bytes,
        saved_bytes,
        savings_percent,
        preset: options.preset,
        page_count,
        images_optimized,
        streams_compressed,
        objects_pruned,
        kept_source_copy,
        warnings,
    })
}

fn collect_compression_warnings(f: &DetectedFeatures, warnings: &mut Vec<String>) {
    let mut push_unique = |msg: &str| {
        if !warnings.iter().any(|w| w == msg) {
            warnings.push(msg.to_string());
        }
    };
    if f.has_signature {
        push_unique("Tanda tangan digital terdeteksi; mengompresi PDF dapat membatalkan validitas tanda tangan digital.");
    }
    if f.has_forms {
        push_unique("Formulir interaktif (AcroForm) terdeteksi; harap verifikasi kembali field formulir setelah kompresi.");
    }
    if f.has_hyperlinks {
        push_unique("Tautan (hyperlink) terdeteksi; tautan dipertahankan secara struktural, harap cek kembali tautan internal.");
    }
    if f.has_transparency {
        push_unique("Transparansi / alpha mask (SMask/Group) terdeteksi; gambar dengan mask transparansi dilewati agar tampilan tidak rusak.");
    }
    if f.has_embedded_fonts {
        push_unique("Font tertanam terdeteksi; teks dan font dipertahankan tanpa rasterisasi.");
    }
}

fn is_image_xobject(stream: &Stream) -> bool {
    matches!(
        stream.dict.get(b"Subtype"),
        Ok(Object::Name(sub)) if sub.as_slice() == b"Image"
    )
}

/// Compresses an uncompressed non-image stream with FlateDecode if doing so reduces its byte size.
fn try_compress_generic_stream(stream: &mut Stream) -> bool {
    if stream.dict.get(b"Filter").is_ok() {
        return false;
    }
    if stream.content.len() < 64 {
        return false;
    }
    let original_len = stream.content.len();
    let mut candidate = stream.clone();
    if candidate.compress().is_ok() && candidate.content.len() < original_len {
        *stream = candidate;
        return true;
    }
    false
}

/// Selectively optimizes an embedded Image XObject (`/Subtype /Image`) without rasterizing pages.
/// Skips images with transparency masks (`/SMask`, `/Mask`, `/ImageMask`) or unsupported color spaces.
/// Replaces the stream only when the re-encoded JPEG is strictly smaller than the original stream.
fn try_optimize_image_xobject(stream: &mut Stream, max_dim_px: u32, jpeg_quality: u8) -> bool {
    // Never touch masked / transparent images so transparency integrity is preserved.
    if stream.dict.get(b"SMask").is_ok() || stream.dict.get(b"Mask").is_ok() {
        return false;
    }
    if matches!(stream.dict.get(b"ImageMask"), Ok(Object::Boolean(true))) {
        return false;
    }

    let width = match stream.dict.get(b"Width").ok().and_then(obj_to_u32) {
        Some(w) if w > 0 => w,
        _ => return false,
    };
    let height = match stream.dict.get(b"Height").ok().and_then(obj_to_u32) {
        Some(h) if h > 0 => h,
        _ => return false,
    };
    let bpc = stream
        .dict
        .get(b"BitsPerComponent")
        .ok()
        .and_then(obj_to_u32)
        .unwrap_or(8);
    if bpc != 8 {
        return false;
    }

    let color_space = match stream.dict.get(b"ColorSpace") {
        Ok(Object::Name(cs)) if cs.as_slice() == b"DeviceRGB" => b"DeviceRGB".as_slice(),
        Ok(Object::Name(cs)) if cs.as_slice() == b"DeviceGray" => b"DeviceGray".as_slice(),
        _ => return false,
    };

    let original_len = stream.content.len();
    if original_len == 0 {
        return false;
    }

    let decoded_img = decode_image_xobject(stream, width, height, color_space);
    let Some(img) = decoded_img else {
        return false;
    };

    let resized = if img.width() > max_dim_px || img.height() > max_dim_px {
        img.resize(max_dim_px, max_dim_px, image::imageops::FilterType::Triangle)
    } else {
        img
    };

    let new_w = resized.width();
    let new_h = resized.height();
    let mut jpeg_buf = Vec::new();
    let encode_ok = if color_space == b"DeviceGray" {
        let gray = resized.to_luma8();
        let mut encoder = JpegEncoder::new_with_quality(&mut jpeg_buf, jpeg_quality);
        encoder
            .encode(gray.as_raw(), new_w, new_h, image::ExtendedColorType::L8)
            .is_ok()
    } else {
        let rgb = resized.to_rgb8();
        let mut encoder = JpegEncoder::new_with_quality(&mut jpeg_buf, jpeg_quality);
        encoder
            .encode(rgb.as_raw(), new_w, new_h, image::ExtendedColorType::Rgb8)
            .is_ok()
    };

    if !encode_ok || jpeg_buf.is_empty() || jpeg_buf.len() >= original_len {
        return false;
    }

    stream.set_plain_content(jpeg_buf);
    stream.dict.set("Filter", Object::Name(b"DCTDecode".to_vec()));
    stream.dict.set("Width", new_w as i64);
    stream.dict.set("Height", new_h as i64);
    stream.dict.set("BitsPerComponent", 8);
    stream
        .dict
        .set("ColorSpace", Object::Name(color_space.to_vec()));
    stream.dict.remove(b"DecodeParms");
    true
}

fn decode_image_xobject(
    stream: &Stream,
    width: u32,
    height: u32,
    color_space: &[u8],
) -> Option<DynamicImage> {
    let filter_name = match stream.dict.get(b"Filter") {
        Ok(Object::Name(n)) => Some(n.as_slice()),
        Err(_) => None,
        _ => return None,
    };

    match filter_name {
        Some(b"DCTDecode") => {
            image::load_from_memory_with_format(&stream.content, ImageFormat::Jpeg).ok()
        }
        Some(b"FlateDecode") => {
            let raw = stream.decompressed_content().ok()?;
            raw_pixels_to_image(raw, width, height, color_space)
        }
        None => raw_pixels_to_image(stream.content.clone(), width, height, color_space),
        _ => None,
    }
}

fn raw_pixels_to_image(
    raw: Vec<u8>,
    width: u32,
    height: u32,
    color_space: &[u8],
) -> Option<DynamicImage> {
    if color_space == b"DeviceRGB" {
        let expected = (width as usize).checked_mul(height as usize)?.checked_mul(3)?;
        if raw.len() != expected {
            return None;
        }
        RgbImage::from_raw(width, height, raw).map(DynamicImage::ImageRgb8)
    } else if color_space == b"DeviceGray" {
        let expected = (width as usize).checked_mul(height as usize)?;
        if raw.len() != expected {
            return None;
        }
        image::GrayImage::from_raw(width, height, raw).map(DynamicImage::ImageLuma8)
    } else {
        None
    }
}

fn obj_to_u32(obj: &Object) -> Option<u32> {
    match obj {
        Object::Integer(i) if *i >= 0 => u32::try_from(*i).ok(),
        _ => None,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfJobOptions {
    pub mode: String,
    pub output_dir: String,
    pub output_name: Option<String>,
    pub output_prefix: Option<String>,
    pub merge_paths: Option<Vec<String>>,
    pub split_mode: Option<PdfSplitMode>,
    pub page_ranges: Option<String>,
    pub page_order: Option<Vec<u32>>,
    pub rotate_angle: Option<i32>,
    pub page_size: Option<PdfPageSize>,
    pub orientation: Option<PdfPageOrientation>,
    pub margin_pt: Option<f64>,
    pub image_format: Option<PdfImageFormat>,
    pub dpi: Option<u32>,
    pub quality: Option<u8>,
    pub compression_preset: Option<PdfCompressionPreset>,
    pub keep_source_if_larger: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfJobOutput {
    pub output_name: String,
    pub output_path: PathBuf,
    pub output_bytes: u64,
    pub detail: Option<String>,
    pub stage_label: String,
    pub warnings: Vec<String>,
}

/// Unified dispatcher for all native PDF job operations executed inside the background worker.
pub fn process_pdf_job<F>(
    job_id: &str,
    source_path: &Path,
    options: &PdfJobOptions,
    cancel_flag: &AtomicBool,
    mut on_progress: F,
) -> Result<PdfJobOutput, PdfEngineError>
where
    F: FnMut(&str, u8),
{
    let mode = options.mode.trim().to_ascii_lowercase();
    match mode.as_str() {
        "merge" => {
            let paths: Vec<PathBuf> = options
                .merge_paths
                .as_ref()
                .map(|list| list.iter().map(PathBuf::from).collect())
                .unwrap_or_else(|| vec![source_path.to_path_buf()]);
            let merge_opts = PdfMergeOptions {
                output_dir: options.output_dir.clone(),
                output_name: options.output_name.clone(),
            };
            let out = merge_pdfs(&paths, &merge_opts, job_id, cancel_flag, |done, total| {
                let pct = ((done as f64 / total.max(1) as f64) * 85.0).round() as u8 + 5;
                let stage = format!("Merging document {} of {}", done, total);
                on_progress(&stage, pct.min(95));
            })?;
            on_progress("Validating output...", 96);
            Ok(PdfJobOutput {
                output_name: out.output_name,
                output_path: out.output_path,
                output_bytes: out.output_bytes,
                detail: Some(format!("{} pages", out.page_count)),
                stage_label: format!("Completed · {} pages", out.page_count),
                warnings: out.warnings,
            })
        }
        "split" => {
            let split_opts = PdfSplitOptions {
                mode: options.split_mode.clone().unwrap_or(PdfSplitMode::Range),
                page_ranges: options.page_ranges.clone(),
                output_dir: options.output_dir.clone(),
                output_prefix: options.output_prefix.clone().or_else(|| options.output_name.clone()),
            };
            let out = split_pdf(source_path, &split_opts, job_id, cancel_flag, |done, total| {
                let pct = ((done as f64 / total.max(1) as f64) * 85.0).round() as u8 + 5;
                let stage = format!("Splitting page {} of {}", done, total);
                on_progress(&stage, pct.min(95));
            })?;
            on_progress("Validating output...", 96);
            let first = out.outputs.first().ok_or_else(|| {
                PdfEngineError::Validation("Split produced no output files".to_string())
            })?;
            let count = out.outputs.len();
            let detail = if count == 1 {
                format!("{} pages", first.page_count)
            } else {
                format!("{} files", count)
            };
            Ok(PdfJobOutput {
                output_name: first.output_name.clone(),
                output_path: first.output_path.clone(),
                output_bytes: out.total_bytes,
                detail: Some(detail.clone()),
                stage_label: format!("Completed · {}", detail),
                warnings: out.warnings,
            })
        }
        "reorder" => {
            let page_order = options.page_order.clone().unwrap_or_default();
            let reorder_opts = PdfReorderOptions {
                page_order,
                output_dir: options.output_dir.clone(),
                output_name: options.output_name.clone(),
            };
            let out = reorder_pdf(source_path, &reorder_opts, job_id, cancel_flag, |done, total| {
                let pct = ((done as f64 / total.max(1) as f64) * 85.0).round() as u8 + 5;
                let stage = format!("Reordering page {} of {}", done, total);
                on_progress(&stage, pct.min(95));
            })?;
            on_progress("Validating output...", 96);
            Ok(PdfJobOutput {
                output_name: out.output_name,
                output_path: out.output_path,
                output_bytes: out.output_bytes,
                detail: Some(format!("{} pages", out.page_count)),
                stage_label: format!("Completed · {} pages", out.page_count),
                warnings: out.warnings,
            })
        }
        "rotate" => {
            let rotate_opts = PdfRotateOptions {
                angle: options.rotate_angle.unwrap_or(90),
                page_ranges: options.page_ranges.clone(),
                output_dir: options.output_dir.clone(),
                output_name: options.output_name.clone(),
            };
            let out = rotate_pdf(source_path, &rotate_opts, job_id, cancel_flag, |done, total| {
                let pct = ((done as f64 / total.max(1) as f64) * 85.0).round() as u8 + 5;
                let stage = format!("Rotating page {} of {}", done, total);
                on_progress(&stage, pct.min(95));
            })?;
            on_progress("Validating output...", 96);
            Ok(PdfJobOutput {
                output_name: out.output_name,
                output_path: out.output_path,
                output_bytes: out.output_bytes,
                detail: Some(format!("{} pages · {}°", out.page_count, rotate_opts.angle)),
                stage_label: format!("Completed · Rotated {}°", rotate_opts.angle),
                warnings: out.warnings,
            })
        }
        "images_to_pdf" => {
            let paths: Vec<PathBuf> = options
                .merge_paths
                .as_ref()
                .map(|list| list.iter().map(PathBuf::from).collect())
                .unwrap_or_else(|| vec![source_path.to_path_buf()]);
            let img_opts = ImagesToPdfOptions {
                page_size: options.page_size.unwrap_or_default(),
                orientation: options.orientation.unwrap_or_default(),
                margin_pt: options.margin_pt.unwrap_or(0.0),
                output_dir: options.output_dir.clone(),
                output_name: options.output_name.clone(),
            };
            let out = images_to_pdf(&paths, &img_opts, job_id, cancel_flag, |done, total| {
                let pct = ((done as f64 / total.max(1) as f64) * 85.0).round() as u8 + 5;
                let stage = format!("Adding image {} of {}", done, total);
                on_progress(&stage, pct.min(95));
            })?;
            on_progress("Validating output...", 96);
            Ok(PdfJobOutput {
                output_name: out.output_name,
                output_path: out.output_path,
                output_bytes: out.output_bytes,
                detail: Some(format!("{} pages", out.page_count)),
                stage_label: format!("Completed · {} pages", out.page_count),
                warnings: out.warnings,
            })
        }
        "pdf_to_images" => {
            let exp_opts = PdfToImagesOptions {
                format: options.image_format.unwrap_or(PdfImageFormat::Png),
                dpi: options.dpi.unwrap_or(150),
                quality: options.quality.unwrap_or(85),
                page_ranges: options.page_ranges.clone(),
                output_dir: options.output_dir.clone(),
                output_prefix: options.output_prefix.clone().or_else(|| options.output_name.clone()),
            };
            let out = pdf_to_images(source_path, &exp_opts, job_id, cancel_flag, |done, total| {
                let pct = ((done as f64 / total.max(1) as f64) * 85.0).round() as u8 + 5;
                let stage = format!("Rendering page {} of {}", done, total);
                on_progress(&stage, pct.min(95));
            })?;
            on_progress("Validating output...", 96);
            let first = out.outputs.first().ok_or_else(|| {
                PdfEngineError::Validation("PDF to Images produced no output files".to_string())
            })?;
            let count = out.outputs.len();
            let detail = format!("{} images ({} DPI)", count, exp_opts.dpi);
            Ok(PdfJobOutput {
                output_name: first.output_name.clone(),
                output_path: first.output_path.clone(),
                output_bytes: out.total_bytes,
                detail: Some(detail.clone()),
                stage_label: format!("Completed · {}", detail),
                warnings: out.warnings,
            })
        }
        "compress" => {
            let comp_opts = PdfCompressOptions {
                preset: options.compression_preset.unwrap_or_default(),
                output_dir: options.output_dir.clone(),
                output_name: options.output_name.clone(),
                keep_source_if_larger: options.keep_source_if_larger.unwrap_or(true),
            };
            let out = compress_pdf(source_path, &comp_opts, job_id, cancel_flag, |done, total| {
                let pct = ((done as f64 / total.max(1) as f64) * 85.0).round() as u8 + 5;
                let stage = format!("Compressing PDF ({}/{})", done, total);
                on_progress(&stage, pct.min(95));
            })?;
            on_progress("Validating output...", 96);
            let stage_label = if out.kept_source_copy {
                "Completed · Already optimal (kept source)".to_string()
            } else if out.savings_percent > 0.0 {
                format!("Completed · Saved {:.1}%", out.savings_percent)
            } else {
                "Completed".to_string()
            };
            let detail = if out.kept_source_copy {
                format!("{} pages · Kept source (0% saved)", out.page_count)
            } else {
                format!("{} pages · Saved {:.1}%", out.page_count, out.savings_percent)
            };
            Ok(PdfJobOutput {
                output_name: out.output_name,
                output_path: out.output_path,
                output_bytes: out.output_bytes,
                detail: Some(detail),
                stage_label,
                warnings: out.warnings,
            })
        }
        other => Err(PdfEngineError::InvalidInput(format!(
            "Unsupported PDF mode: {}",
            other
        ))),
    }
}

/// Pure-Rust standard Base64 encoder (used for lazy PDF thumbnail data URLs without extra crate deps).
pub fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((bytes.len() + 2) / 3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}
