use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use lopdf::{dictionary, Document, Object, ObjectId};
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
        "lopdf 0.34 active for Inspect, Merge, Split, Reorder. pdfium.dll not found locally (optional; needed only for page rendering/thumbnails).".to_string()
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
}

fn detect_document_features(doc: &Document) -> DetectedFeatures {
    let mut has_signature = false;
    let mut has_forms = false;
    let mut has_hyperlinks = false;
    let mut has_outlines = false;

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
        if let Object::Dictionary(dict) = obj {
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
        }
    }

    DetectedFeatures {
        has_signature,
        has_forms,
        has_hyperlinks,
        has_outlines,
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
