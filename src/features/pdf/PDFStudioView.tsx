import { useRef, useState } from "react";
import {
  AlertTriangle,
  ArrowDown,
  ArrowUp,
  ChevronLeft,
  ChevronRight,
  FileDown,
  FileText,
  FolderOpen,
  GripVertical,
  Layers,
  Minimize2,
  Plus,
  Scissors,
  Sparkles,
  Trash2,
  Upload,
  ZoomIn,
  ZoomOut,
} from "lucide-react";
import pdfGlassIcon from "../../assets/icons/pdf-glass.webp";
import { GlassSelect } from "../../components/GlassSelect";
import { formatBytes } from "../../services";

export interface PdfDocItem {
  id: string;
  name: string;
  sizeBytes: number;
  pageCount: number;
  accent: string;
}

export interface PdfJobOptions {
  mode: "merge" | "split" | "compress" | "export";
  outputName: string;
  outputDir: string;
  compression: "standard" | "high" | "max";
  exportFormat: "pdf" | "png" | "jpeg";
  pageSize: "original" | "a4" | "letter";
  docs: PdfDocItem[];
}

interface PDFStudioViewProps {
  defaultOutputDir: string;
  initialDocs?: PdfDocItem[];
  onEnqueuePdfDemo: (options: PdfJobOptions) => void;
}

const SAMPLE_DOCS: PdfDocItem[] = [
  {
    id: "pdf-sample-1",
    name: "Indonesia Highlights.pdf",
    sizeBytes: 4_820_000,
    pageCount: 3,
    accent: "from-sky-500/25 via-indigo-500/20 to-amber-500/25",
  },
  {
    id: "pdf-sample-2",
    name: "Indonesia Islands Guide.pdf",
    sizeBytes: 3_640_000,
    pageCount: 3,
    accent: "from-rose-500/25 via-violet-500/20 to-emerald-500/25",
  },
];

export function PDFStudioView({
  defaultOutputDir,
  initialDocs,
  onEnqueuePdfDemo,
}: PDFStudioViewProps) {
  const fileRef = useRef<HTMLInputElement>(null);
  const [docs, setDocs] = useState<PdfDocItem[]>(initialDocs ?? []);
  const [isDragging, setIsDragging] = useState(false);
  const [dragDocId, setDragDocId] = useState<string | null>(null);
  const [mode, setMode] = useState<PdfJobOptions["mode"]>("merge");
  const [outputName, setOutputName] = useState("Merged-Document.pdf");
  const [outputDir, setOutputDir] = useState(defaultOutputDir);
  const [compression, setCompression] = useState<PdfJobOptions["compression"]>("standard");
  const [exportFormat, setExportFormat] = useState<PdfJobOptions["exportFormat"]>("pdf");
  const [pageSize, setPageSize] = useState<PdfJobOptions["pageSize"]>("original");
  const [selectedGlobalPage, setSelectedGlobalPage] = useState(1);
  const [zoomPct, setZoomPct] = useState(100);
  const [validationError, setValidationError] = useState<string | null>(null);

  const totalPages = docs.reduce((sum, d) => sum + d.pageCount, 0);
  const totalBytes = docs.reduce((sum, d) => sum + d.sizeBytes, 0);

  // Resolve selected global page to (doc, localPage)
  const resolvedSelection = (() => {
    let cursor = 0;
    for (const d of docs) {
      if (selectedGlobalPage <= cursor + d.pageCount) {
        return { doc: d, localPage: selectedGlobalPage - cursor };
      }
      cursor += d.pageCount;
    }
    return docs[0] ? { doc: docs[0], localPage: 1 } : null;
  })();

  const handleFilesAdded = (files: FileList) => {
    const next: PdfDocItem[] = [];
    for (const f of Array.from(files)) {
      if (!f.name.toLowerCase().endsWith(".pdf") && f.type !== "application/pdf") {
        setValidationError(`Unsupported file "${f.name}". Please add PDF documents only.`);
        return;
      }
      next.push({
        id: `pdf-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
        name: f.name,
        sizeBytes: f.size || 2_100_000,
        pageCount: 3,
        accent: "from-rose-500/25 via-amber-500/20 to-violet-500/25",
      });
    }
    setDocs((prev) => [...prev, ...next]);
    setValidationError(null);
  };

  const handleLoadSamples = () => {
    setDocs(SAMPLE_DOCS);
    setSelectedGlobalPage(1);
    setOutputName("Indonesia-Travel-Merged.pdf");
    setValidationError(null);
  };

  const moveDoc = (index: number, delta: -1 | 1) => {
    const target = index + delta;
    if (target < 0 || target >= docs.length) return;
    setDocs((prev) => {
      const copy = [...prev];
      const [item] = copy.splice(index, 1);
      copy.splice(target, 0, item);
      return copy;
    });
  };

  const removeDoc = (id: string) => {
    setDocs((prev) => {
      const next = prev.filter((d) => d.id !== id);
      const nextTotal = next.reduce((s, d) => s + d.pageCount, 0);
      if (selectedGlobalPage > nextTotal) {
        setSelectedGlobalPage(Math.max(1, nextTotal));
      }
      return next;
    });
  };

  const mergeDisabled = mode === "merge" && docs.length < 2;

  const handleSubmit = () => {
    if (docs.length === 0) {
      setValidationError("Add at least one PDF document first.");
      return;
    }
    if (mergeDisabled) {
      setValidationError("Merge requires at least two PDF documents.");
      return;
    }
    if (!outputName.trim() || !outputDir.trim()) {
      setValidationError("Output filename and folder cannot be empty.");
      return;
    }
    setValidationError(null);
    onEnqueuePdfDemo({
      mode,
      outputName: outputName.trim(),
      outputDir: outputDir.trim(),
      compression,
      exportFormat,
      pageSize,
      docs,
    });
  };

  const actionLabel =
    mode === "merge"
      ? "Merge PDFs"
      : mode === "split"
        ? "Split PDF"
        : mode === "compress"
          ? "Compress PDF"
          : "Export pages";

  return (
    <div className="space-y-4">
      <input
        ref={fileRef}
        type="file"
        accept="application/pdf,.pdf"
        multiple
        className="hidden"
        onChange={(e) => {
          if (e.target.files?.length) handleFilesAdded(e.target.files);
          e.target.value = "";
        }}
      />

      {docs.length === 0 ? (
        <section
          onDragOver={(e) => {
            e.preventDefault();
            setIsDragging(true);
          }}
          onDragLeave={() => setIsDragging(false)}
          onDrop={(e) => {
            e.preventDefault();
            setIsDragging(false);
            if (e.dataTransfer.files?.length) handleFilesAdded(e.dataTransfer.files);
          }}
          className={`studio-banner-pdf flex min-h-[340px] flex-col items-center justify-center rounded-[24px] p-8 text-center transition-all ${
            isDragging ? "ring-2 ring-rose-500 ring-offset-2 ring-offset-[var(--bg-canvas)]" : ""
          }`}
        >
          <img
            src={pdfGlassIcon}
            alt=""
            aria-hidden="true"
            className="h-24 w-24 select-none object-contain drop-shadow-[0_12px_20px_rgba(244,63,94,0.18)]"
          />
          <h2 className="mt-4 text-[24px] font-bold tracking-tight text-[var(--text-primary)]">
            Drop PDF documents to organize
          </h2>
          <p className="mt-1.5 max-w-md text-[14px] text-[var(--text-secondary)]">
            Merge multiple PDFs, reorder pages, split ranges, compress file size, or export pages to images locally.
          </p>

          {validationError && (
            <div
              role="alert"
              className="mt-4 flex items-center gap-2 rounded-[12px] border border-rose-500/30 bg-rose-500/10 px-4 py-2.5 text-[13px] text-rose-700 dark:text-rose-200"
            >
              <AlertTriangle className="h-4 w-4 shrink-0" aria-hidden="true" />
              <span>{validationError}</span>
            </div>
          )}

          <div className="mt-6 flex flex-wrap justify-center gap-3">
            <button
              type="button"
              onClick={() => fileRef.current?.click()}
              className="inline-flex h-11 cursor-pointer items-center gap-2 rounded-[12px] bg-[var(--accent-primary)] px-5 text-[14px] font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90"
            >
              <Upload className="h-4 w-4" aria-hidden="true" />
              <span>Browse files</span>
            </button>
            <button
              type="button"
              onClick={handleLoadSamples}
              className="inline-flex h-11 cursor-pointer items-center gap-2 rounded-[12px] border border-[var(--border-strong)] bg-[var(--bg-surface)] px-5 text-[14px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-elevated)]"
            >
              <Sparkles className="h-4 w-4 text-rose-500" aria-hidden="true" />
              <span>Load sample PDFs (Demo)</span>
            </button>
          </div>
        </section>
      ) : (
        <>
          {/* 1. File Summary Banner (Video.png order, single Add files button) */}
          <section className="studio-banner-pdf flex flex-wrap items-center justify-between gap-4 rounded-[20px] px-5 py-4">
            <div className="flex min-w-0 items-center gap-4">
              <img
                src={pdfGlassIcon}
                alt=""
                aria-hidden="true"
                className="h-14 w-14 shrink-0 select-none object-contain"
              />
              <div className="min-w-0">
                <h2 className="truncate text-[20px] font-bold tracking-tight text-[var(--text-primary)]">
                  {docs.length} {docs.length === 1 ? "document" : "documents"} · {totalPages} pages
                </h2>
                <p className="mt-0.5 text-[13px] text-[var(--text-secondary)]">
                  Total {formatBytes(totalBytes)} · Drag or use arrows to reorder documents
                </p>
              </div>
            </div>

            <div className="flex shrink-0 items-center gap-2">
              <button
                type="button"
                onClick={() => fileRef.current?.click()}
                className="inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-[10px] bg-[var(--accent-primary)] px-3.5 text-[13px] font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90"
              >
                <Plus className="h-4 w-4" aria-hidden="true" />
                <span>Add files</span>
              </button>
              <button
                type="button"
                onClick={() => {
                  setDocs([]);
                  setSelectedGlobalPage(1);
                }}
                className="inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-surface)]/90 px-3 text-[13px] font-medium text-[var(--text-secondary)] transition-colors hover:bg-rose-500/10 hover:text-rose-600 dark:hover:text-rose-300"
              >
                <Trash2 className="h-3.5 w-3.5" aria-hidden="true" />
                <span>Clear all</span>
              </button>
            </div>
          </section>

          {/* 2. Operation Tabs */}
          <div
            role="tablist"
            aria-label="PDF operations"
            className="studio-card grid grid-cols-2 gap-1.5 rounded-[16px] p-1.5 sm:grid-cols-4"
          >
            {(
              [
                ["merge", "Merge", Layers],
                ["split", "Split", Scissors],
                ["compress", "Compress", Minimize2],
                ["export", "Export", FileDown],
              ] as const
            ).map(([id, label, Icon]) => {
              const active = mode === id;
              return (
                <button
                  key={id}
                  role="tab"
                  type="button"
                  aria-selected={active}
                  onClick={() => setMode(id)}
                  className={`inline-flex h-10 cursor-pointer items-center justify-center gap-2 rounded-[11px] px-3 text-[14px] transition-colors ${
                    active
                      ? "bg-[var(--accent-primary)] font-semibold text-[var(--accent-primary-fg)]"
                      : "font-medium text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                  }`}
                >
                  <Icon className="h-4 w-4 shrink-0" aria-hidden="true" />
                  <span>{label}</span>
                </button>
              );
            })}
          </div>

          {/* 3. Main Workspace: Document Groups + Large Preview | Single Output Panel */}
          <div className="grid grid-cols-1 gap-4 min-[880px]:grid-cols-[minmax(0,1fr)_360px]">
            {/* Left: Document Groups & Selected Page Preview */}
            <div className="space-y-4">
              {/* Document Groups */}
              <div className="space-y-3">
                {docs.map((doc, docIdx) => {
                  const pageOffset = docs
                    .slice(0, docIdx)
                    .reduce((sum, d) => sum + d.pageCount, 0);

                  return (
                    <div
                      key={doc.id}
                      draggable
                      onDragStart={() => setDragDocId(doc.id)}
                      onDragOver={(e) => e.preventDefault()}
                      onDrop={() => {
                        if (!dragDocId || dragDocId === doc.id) return;
                        const fromIdx = docs.findIndex((d) => d.id === dragDocId);
                        if (fromIdx === -1) return;
                        setDocs((prev) => {
                          const copy = [...prev];
                          const [moved] = copy.splice(fromIdx, 1);
                          copy.splice(docIdx, 0, moved);
                          return copy;
                        });
                        setDragDocId(null);
                      }}
                      className="studio-card rounded-[18px] p-4"
                    >
                      <div className="flex items-center justify-between gap-2">
                        <div className="flex min-w-0 items-center gap-2.5">
                          <GripVertical
                            className="h-4 w-4 shrink-0 cursor-grab text-[var(--text-muted)]"
                            aria-hidden="true"
                          />
                          <FileText
                            className="h-4 w-4 shrink-0 text-rose-500"
                            aria-hidden="true"
                          />
                          <span className="truncate text-[14px] font-semibold text-[var(--text-primary)]">
                            {doc.name}
                          </span>
                          <span className="shrink-0 text-[12px] text-[var(--text-muted)]">
                            {doc.pageCount} pages · {formatBytes(doc.sizeBytes)}
                          </span>
                        </div>

                        <div className="flex shrink-0 items-center gap-1">
                          <button
                            type="button"
                            disabled={docIdx === 0}
                            onClick={() => moveDoc(docIdx, -1)}
                            aria-label={`Move ${doc.name} up`}
                            className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] disabled:opacity-35"
                          >
                            <ArrowUp className="h-3.5 w-3.5" aria-hidden="true" />
                          </button>
                          <button
                            type="button"
                            disabled={docIdx === docs.length - 1}
                            onClick={() => moveDoc(docIdx, 1)}
                            aria-label={`Move ${doc.name} down`}
                            className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] disabled:opacity-35"
                          >
                            <ArrowDown className="h-3.5 w-3.5" aria-hidden="true" />
                          </button>
                          <button
                            type="button"
                            onClick={() => removeDoc(doc.id)}
                            aria-label={`Remove ${doc.name}`}
                            className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md text-[var(--text-muted)] hover:bg-rose-500/10 hover:text-rose-600 dark:hover:text-rose-300"
                          >
                            <Trash2 className="h-3.5 w-3.5" aria-hidden="true" />
                          </button>
                        </div>
                      </div>

                      {/* Page Thumbnails */}
                      <div className="mt-3 grid grid-cols-3 gap-2.5 sm:grid-cols-4 md:grid-cols-6">
                        {Array.from({ length: doc.pageCount }, (_, i) => {
                          const globalIdx = pageOffset + i + 1;
                          const isSelected = selectedGlobalPage === globalIdx;
                          return (
                            <button
                              key={globalIdx}
                              type="button"
                              onClick={() => setSelectedGlobalPage(globalIdx)}
                              className={`relative flex aspect-[4/3] cursor-pointer flex-col items-center justify-center rounded-[10px] border bg-gradient-to-br p-2 text-center transition-all ${
                                doc.accent
                              } ${
                                isSelected
                                  ? "border-rose-500 ring-2 ring-rose-500/35"
                                  : "border-[var(--border-subtle)] hover:border-[var(--border-strong)]"
                              }`}
                            >
                              <span className="text-[11px] font-medium text-[var(--text-primary)]">
                                Page {i + 1}
                              </span>
                              <span className="absolute bottom-1 right-1.5 rounded bg-black/55 px-1.5 py-0.5 text-[10px] font-semibold text-white">
                                {globalIdx}
                              </span>
                            </button>
                          );
                        })}
                      </div>
                    </div>
                  );
                })}
              </div>

              {/* Large Selected Page Preview */}
              {resolvedSelection && (
                <div className="studio-card rounded-[20px] p-4">
                  <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                    <div className="flex items-center gap-2">
                      <button
                        type="button"
                        disabled={selectedGlobalPage <= 1}
                        onClick={() => setSelectedGlobalPage((p) => Math.max(1, p - 1))}
                        aria-label="Previous page"
                        className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] disabled:opacity-35"
                      >
                        <ChevronLeft className="h-4 w-4" aria-hidden="true" />
                      </button>
                      <button
                        type="button"
                        disabled={selectedGlobalPage >= totalPages}
                        onClick={() =>
                          setSelectedGlobalPage((p) => Math.min(totalPages, p + 1))
                        }
                        aria-label="Next page"
                        className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] disabled:opacity-35"
                      >
                        <ChevronRight className="h-4 w-4" aria-hidden="true" />
                      </button>
                      <span className="text-[13px] font-medium text-[var(--text-primary)]">
                        {selectedGlobalPage} / {totalPages}
                      </span>
                      <span className="text-[13px] text-[var(--text-muted)]">
                        · {resolvedSelection.doc.name} (Page {resolvedSelection.localPage})
                      </span>
                    </div>

                    <div className="flex items-center gap-1">
                      <button
                        type="button"
                        onClick={() => setZoomPct((z) => Math.max(50, z - 25))}
                        aria-label="Zoom out preview"
                        className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
                      >
                        <ZoomOut className="h-3.5 w-3.5" aria-hidden="true" />
                      </button>
                      <span className="w-11 text-center text-[12px] text-[var(--text-secondary)]">
                        {zoomPct}%
                      </span>
                      <button
                        type="button"
                        onClick={() => setZoomPct((z) => Math.min(150, z + 25))}
                        aria-label="Zoom in preview"
                        className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
                      >
                        <ZoomIn className="h-3.5 w-3.5" aria-hidden="true" />
                      </button>
                    </div>
                  </div>

                  <div className="flex h-52 items-center justify-center overflow-hidden rounded-[14px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] p-6">
                    <div
                      className={`flex h-full w-full max-w-md flex-col items-center justify-center rounded-[12px] border border-[var(--border-subtle)] bg-gradient-to-br p-5 text-center transition-transform ${resolvedSelection.doc.accent}`}
                      style={{ transform: `scale(${zoomPct / 100})` }}
                    >
                      <FileText className="h-8 w-8 text-[var(--text-primary)] opacity-80" aria-hidden="true" />
                      <p className="mt-2 text-[16px] font-bold text-[var(--text-primary)]">
                        {resolvedSelection.doc.name}
                      </p>
                      <p className="mt-1 text-[13px] text-[var(--text-secondary)]">
                        Page {resolvedSelection.localPage} of {resolvedSelection.doc.pageCount} (Demo preview)
                      </p>
                    </div>
                  </div>
                </div>
              )}
            </div>

            {/* Right: Unified Output Options Panel (360px) */}
            <aside className="studio-card flex flex-col justify-between gap-5 rounded-[20px] p-5">
              <div className="space-y-4">
                <div className="studio-banner-pdf flex items-center gap-3 rounded-[14px] px-4 py-3">
                  <img
                    src={pdfGlassIcon}
                    alt=""
                    aria-hidden="true"
                    className="h-10 w-10 shrink-0 select-none object-contain"
                  />
                  <div>
                    <p className="text-[16px] font-bold text-[var(--text-primary)]">
                      {docs.length} {docs.length === 1 ? "file" : "files"} · {totalPages} pages
                    </p>
                    <p className="text-[12px] text-[var(--text-secondary)]">
                      {formatBytes(totalBytes)} total
                    </p>
                  </div>
                </div>

                {/* Output name */}
                <div>
                  <label htmlFor="pdf-out-name" className="text-[13px] font-medium text-[var(--text-secondary)]">
                    Output name
                  </label>
                  <input
                    id="pdf-out-name"
                    type="text"
                    value={outputName}
                    onChange={(e) => setOutputName(e.target.value)}
                    className="mt-1.5 w-full rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3 py-2 text-[14px] text-[var(--text-primary)]"
                  />
                </div>

                {/* Output format */}
                <div className="flex items-center justify-between gap-3">
                  <label htmlFor="pdf-format" className="text-[14px] font-medium text-[var(--text-secondary)]">
                    Output format
                  </label>
                  <GlassSelect
                    id="pdf-format"
                    ariaLabel="Output format"
                    value={exportFormat}
                    onChange={(val) => setExportFormat(val)}
                    className="w-44"
                    align="right"
                    options={[
                      { value: "pdf", label: "PDF (Recommended)" },
                      { value: "png", label: "PNG images" },
                      { value: "jpeg", label: "JPEG images" },
                    ]}
                  />
                </div>

                {/* Page size */}
                <div className="flex items-center justify-between gap-3">
                  <label htmlFor="pdf-size" className="text-[14px] font-medium text-[var(--text-secondary)]">
                    Page size
                  </label>
                  <GlassSelect
                    id="pdf-size"
                    ariaLabel="Page size"
                    value={pageSize}
                    onChange={(val) => setPageSize(val)}
                    className="w-44"
                    align="right"
                    options={[
                      { value: "original", label: "Keep original" },
                      { value: "a4", label: "A4" },
                      { value: "letter", label: "US Letter" },
                    ]}
                  />
                </div>

                {/* Compression */}
                <div className="flex items-center justify-between gap-3">
                  <label htmlFor="pdf-comp" className="text-[14px] font-medium text-[var(--text-secondary)]">
                    Compression
                  </label>
                  <GlassSelect
                    id="pdf-comp"
                    ariaLabel="Compression"
                    value={compression}
                    onChange={(val) => setCompression(val)}
                    className="w-44"
                    align="right"
                    options={[
                      { value: "standard", label: "Standard (Balanced)" },
                      { value: "high", label: "High compression" },
                      { value: "max", label: "Maximum (Smallest)" },
                    ]}
                  />
                </div>

                {/* Output folder */}
                <div>
                  <label htmlFor="pdf-out-dir" className="text-[13px] font-medium text-[var(--text-secondary)]">
                    Output folder
                  </label>
                  <div className="mt-1.5 flex items-center gap-2 rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3 py-2">
                    <FolderOpen className="h-4 w-4 shrink-0 text-[var(--text-muted)]" aria-hidden="true" />
                    <input
                      id="pdf-out-dir"
                      type="text"
                      value={outputDir}
                      onChange={(e) => setOutputDir(e.target.value)}
                      className="w-full bg-transparent text-[13px] text-[var(--text-primary)] focus:outline-none"
                    />
                  </div>
                </div>

                {mergeDisabled && (
                  <p className="rounded-[10px] border border-amber-500/35 bg-amber-500/12 px-3 py-2 text-[13px] text-amber-900 dark:text-amber-200">
                    Add at least one more PDF file to enable Merge.
                  </p>
                )}

                {validationError && (
                  <p
                    role="alert"
                    className="rounded-[10px] border border-rose-500/30 bg-rose-500/10 px-3 py-2 text-[13px] text-rose-700 dark:text-rose-200"
                  >
                    {validationError}
                  </p>
                )}
              </div>

              <button
                type="button"
                disabled={mergeDisabled}
                onClick={handleSubmit}
                className="inline-flex h-12 w-full cursor-pointer items-center justify-center gap-2 rounded-[12px] bg-[var(--accent-primary)] px-4 text-[14px] font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-45"
              >
                <Layers className="h-4 w-4" aria-hidden="true" />
                <span>{actionLabel}</span>
              </button>
            </aside>
          </div>
        </>
      )}
    </div>
  );
}
