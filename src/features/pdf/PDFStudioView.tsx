import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  AlertTriangle,
  ArrowDown,
  ArrowUp,
  ChevronLeft,
  ChevronRight,
  FileDown,
  FileImage,
  FileText,
  FolderOpen,
  GripVertical,
  ImagePlus,
  Layers,
  Lock,
  Minimize2,
  Plus,
  Redo2,
  RotateCw,
  Scissors,
  ShieldAlert,
  Sparkles,
  Trash2,
  Undo2,
  Upload,
  ZoomIn,
  ZoomOut,
} from "lucide-react";
import pdfGlassIcon from "../../assets/icons/pdf-glass.webp";
import { GlassSelect } from "../../components/GlassSelect";
import { formatBytes, getJettKitService } from "../../services";
import type { JobItem, PdfJobOptions, PdfOperationMode } from "../../services/types";

export interface PdfDocItem {
  id: string;
  name: string;
  path?: string;
  sizeBytes: number;
  pageCount: number;
  isEncrypted?: boolean;
  hasSignature?: boolean;
  pdfWarnings?: string[];
  accent: string;
}

export interface PdfImageItem {
  id: string;
  name: string;
  path?: string;
  sizeBytes: number;
  width?: number;
  height?: number;
}

interface PdfPageTile {
  id: string;
  docId: string;
  docName: string;
  docPath?: string;
  originalPage: number; // 1-based
  rotation: 0 | 90 | 180 | 270;
  accent: string;
}

export interface PdfStudioSubmitPayload {
  sourcePath: string;
  options: PdfJobOptions;
  summary: {
    title: string;
    sourceName: string;
    outputName: string;
    totalBytes: number;
    fileCount: number;
  };
}

interface PDFStudioViewProps {
  defaultOutputDir: string;
  initialDocs?: PdfDocItem[];
  recentPdfJobs?: JobItem[];
  onEnqueuePdf: (payload: PdfStudioSubmitPayload) => void;
}

type StudioTab =
  | "merge"
  | "organize"
  | "split"
  | "compress"
  | "pdf_to_images"
  | "images_to_pdf";

const DOC_ACCENTS = [
  "from-sky-500/20 via-indigo-500/15 to-amber-500/20",
  "from-rose-500/20 via-violet-500/15 to-emerald-500/20",
  "from-amber-500/20 via-rose-500/15 to-sky-500/20",
  "from-emerald-500/20 via-teal-500/15 to-indigo-500/20",
];

const SAMPLE_DOCS: PdfDocItem[] = [
  {
    id: "pdf-sample-1",
    name: "Indonesia Highlights.pdf",
    sizeBytes: 4_820_000,
    pageCount: 6,
    isEncrypted: false,
    hasSignature: false,
    accent: DOC_ACCENTS[0],
  },
  {
    id: "pdf-sample-2",
    name: "Indonesia Islands Guide.pdf",
    sizeBytes: 3_640_000,
    pageCount: 4,
    isEncrypted: false,
    hasSignature: true,
    pdfWarnings: [
      "PDF memiliki tanda tangan digital; memodifikasi dokumen dapat membatalkan validitas tanda tangan.",
    ],
    accent: DOC_ACCENTS[1],
  },
];

function buildPagesForDoc(doc: PdfDocItem): PdfPageTile[] {
  const count = Math.max(1, doc.pageCount);
  return Array.from({ length: count }, (_, idx) => ({
    id: `${doc.id}-p-${idx + 1}`,
    docId: doc.id,
    docName: doc.name,
    docPath: doc.path,
    originalPage: idx + 1,
    rotation: 0,
    accent: doc.accent,
  }));
}

function estimateCompressedBytes(
  originalBytes: number,
  preset: "low" | "balanced" | "high"
): number {
  const ratio = preset === "low" ? 0.84 : preset === "balanced" ? 0.64 : 0.45;
  return Math.max(4096, Math.round(originalBytes * ratio));
}

const GRID_COLS = 5;
const ROW_HEIGHT_PX = 148;
const VIEWPORT_HEIGHT_PX = 360;
const OVERSCAN_ROWS = 2;

export function PDFStudioView({
  defaultOutputDir,
  initialDocs,
  recentPdfJobs = [],
  onEnqueuePdf,
}: PDFStudioViewProps) {
  const jettkitService = getJettKitService();
  const isNative = jettkitService.mode === "native";
  const pdfFileRef = useRef<HTMLInputElement>(null);
  const imgFileRef = useRef<HTMLInputElement>(null);
  const gridScrollRef = useRef<HTMLDivElement>(null);

  const [docs, setDocs] = useState<PdfDocItem[]>(initialDocs ?? []);
  const [imageItems, setImageItems] = useState<PdfImageItem[]>([]);
  const [pages, setPages] = useState<PdfPageTile[]>(() =>
    (initialDocs ?? []).flatMap(buildPagesForDoc)
  );
  const [undoStack, setUndoStack] = useState<PdfPageTile[][]>([]);
  const [redoStack, setRedoStack] = useState<PdfPageTile[][]>([]);

  const [tab, setTab] = useState<StudioTab>("merge");
  const [isDragging, setIsDragging] = useState(false);
  const [dragDocId, setDragDocId] = useState<string | null>(null);
  const [dragPageId, setDragPageId] = useState<string | null>(null);

  // Multi-select state for pages
  const [selectedPageIds, setSelectedPageIds] = useState<Set<string>>(() => {
    const first = (initialDocs ?? []).flatMap(buildPagesForDoc)[0];
    return first ? new Set([first.id]) : new Set();
  });
  const [activePageId, setActivePageId] = useState<string | null>(() => {
    const first = (initialDocs ?? []).flatMap(buildPagesForDoc)[0];
    return first ? first.id : null;
  });
  const [lastClickedIdx, setLastClickedIdx] = useState<number | null>(0);
  const [zoomPct, setZoomPct] = useState(100);
  const [scrollTop, setScrollTop] = useState(0);

  // Lazy thumbnail cache (key: `${docPath}#${originalPage}#${width}`)
  const [thumbMap, setThumbMap] = useState<Record<string, string>>({});
  const [pdfiumUnavailable, setPdfiumUnavailable] = useState(false);
  const inflightThumbs = useRef<Set<string>>(new Set());

  // Output & operation options
  const [outputName, setOutputName] = useState("Merged-Document.pdf");
  const [outputDir, setOutputDir] = useState(defaultOutputDir);
  const [splitMode, setSplitMode] = useState<"range" | "per_page">("range");
  const [pageRanges, setPageRanges] = useState("1-3");
  const [rotateAngle, setRotateAngle] = useState<90 | 180 | 270>(90);
  const [compressionPreset, setCompressionPreset] = useState<"low" | "balanced" | "high">(
    "balanced"
  );
  const [keepSourceIfLarger, setKeepSourceIfLarger] = useState(true);
  const [exportImageFormat, setExportImageFormat] = useState<"png" | "jpeg" | "webp">("png");
  const [exportDpi, setExportDpi] = useState<number>(150);
  const [exportQuality, setExportQuality] = useState<number>(85);
  const [imgPageSize, setImgPageSize] = useState<"auto" | "a4" | "letter">("auto");
  const [imgOrientation, setImgOrientation] = useState<"auto" | "portrait" | "landscape">("auto");
  const [imgMarginPt, setImgMarginPt] = useState<number>(24);
  const [validationError, setValidationError] = useState<string | null>(null);
  const [isLoadingFiles, setIsLoadingFiles] = useState(false);

  // Sync default output dir if user updates settings
  useEffect(() => {
    if (!outputDir && defaultOutputDir) {
      setOutputDir(defaultOutputDir);
    }
  }, [defaultOutputDir, outputDir]);

  // Helper to mutate pages with Undo/Redo history
  const commitPageChange = useCallback(
    (updater: (prev: PdfPageTile[]) => PdfPageTile[]) => {
      setPages((prev) => {
        const next = updater(prev);
        if (next === prev) return prev;
        setUndoStack((u) => [...u.slice(-29), prev]);
        setRedoStack([]);
        return next;
      });
    },
    []
  );

  const handleUndo = useCallback(() => {
    setUndoStack((u) => {
      if (u.length === 0) return u;
      const previous = u[u.length - 1];
      setPages((current) => {
        setRedoStack((r) => [...r.slice(-29), current]);
        return previous;
      });
      return u.slice(0, -1);
    });
  }, []);

  const handleRedo = useCallback(() => {
    setRedoStack((r) => {
      if (r.length === 0) return r;
      const next = r[r.length - 1];
      setPages((current) => {
        setUndoStack((u) => [...u.slice(-29), current]);
        return next;
      });
      return r.slice(0, -1);
    });
  }, []);

  const moveActivePage = useCallback(
    (delta: -1 | 1) => {
      if (!activePageId) return;
      commitPageChange((prev) => {
        const idx = prev.findIndex((p) => p.id === activePageId);
        if (idx === -1) return prev;
        const targetIdx = idx + delta;
        if (targetIdx < 0 || targetIdx >= prev.length) return prev;
        const copy = [...prev];
        const [moved] = copy.splice(idx, 1);
        copy.splice(targetIdx, 0, moved);
        return copy;
      });
    },
    [activePageId, commitPageChange]
  );

  // Keyboard shortcuts for Undo/Redo and page reorder inside PDF Studio
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      if (target && (target.tagName === "INPUT" || target.tagName === "TEXTAREA")) return;
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "z" && !e.shiftKey) {
        if (undoStack.length > 0) {
          e.preventDefault();
          handleUndo();
        }
      } else if (
        (e.ctrlKey || e.metaKey) &&
        (e.key.toLowerCase() === "y" || (e.shiftKey && e.key.toLowerCase() === "z"))
      ) {
        if (redoStack.length > 0) {
          e.preventDefault();
          handleRedo();
        }
      } else if (e.altKey && e.key === "ArrowLeft") {
        e.preventDefault();
        moveActivePage(-1);
      } else if (e.altKey && e.key === "ArrowRight") {
        e.preventDefault();
        moveActivePage(1);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [handleUndo, handleRedo, undoStack.length, redoStack.length, moveActivePage]);

  // Derived metrics & security checks
  const totalPages = pages.length;
  const totalBytes = docs.reduce((sum, d) => sum + d.sizeBytes, 0);
  const encryptedDocs = useMemo(() => docs.filter((d) => d.isEncrypted), [docs]);
  const hasEncryptedDoc = encryptedDocs.length > 0;
  const allWarnings = useMemo(() => {
    const set = new Set<string>();
    for (const d of docs) {
      if (d.isEncrypted) continue;
      for (const w of d.pdfWarnings ?? []) {
        set.add(w);
      }
    }
    return Array.from(set);
  }, [docs]);

  const activePage = useMemo(
    () => pages.find((p) => p.id === activePageId) ?? pages[0] ?? null,
    [pages, activePageId]
  );
  const activePageIndex = activePage ? pages.findIndex((p) => p.id === activePage.id) : -1;

  // Virtualized rows calculation for large documents
  const totalRows = Math.ceil(pages.length / GRID_COLS);
  const startRow = Math.max(0, Math.floor(scrollTop / ROW_HEIGHT_PX) - OVERSCAN_ROWS);
  const visibleRowCount = Math.ceil(VIEWPORT_HEIGHT_PX / ROW_HEIGHT_PX) + OVERSCAN_ROWS * 2;
  const endRow = Math.min(totalRows, startRow + visibleRowCount);
  const visibleStartIdx = startRow * GRID_COLS;
  const visibleEndIdx = Math.min(pages.length, endRow * GRID_COLS);
  const visiblePages = useMemo(
    () => pages.slice(visibleStartIdx, visibleEndIdx),
    [pages, visibleStartIdx, visibleEndIdx]
  );

  // Lazy thumbnail loader for visible pages + active preview
  const requestThumbnail = useCallback(
    (docPath: string | undefined, originalPage: number, maxWidth: number) => {
      if (!isNative || !docPath || pdfiumUnavailable || !jettkitService.renderPdfThumbnail) return;
      const key = `${docPath}#${originalPage}#${maxWidth}`;
      if (thumbMap[key] || inflightThumbs.current.has(key)) return;
      inflightThumbs.current.add(key);

      jettkitService
        .renderPdfThumbnail(docPath, originalPage, maxWidth)
        .then((res) => {
          setThumbMap((prev) => ({ ...prev, [key]: res.dataUrl }));
        })
        .catch((err: unknown) => {
          const msg = err instanceof Error ? err.message : String(err);
          const lower = msg.toLowerCase();
          // Only mark PDFium unavailable on explicit engine load error, never on document errors (encrypted/corrupt).
          if (
            lower.includes("[pdfium_unavailable]") ||
            (lower.includes("pdfium.dll") && lower.includes("not available"))
          ) {
            setPdfiumUnavailable(true);
          }
        })
        .finally(() => {
          inflightThumbs.current.delete(key);
        });
    },
    [isNative, pdfiumUnavailable, thumbMap]
  );

  useEffect(() => {
    if (!isNative || pdfiumUnavailable) return;
    for (const p of visiblePages) {
      if (p.docPath) {
        requestThumbnail(p.docPath, p.originalPage, 220);
      }
    }
  }, [isNative, pdfiumUnavailable, visiblePages, requestThumbnail]);

  useEffect(() => {
    if (!isNative || pdfiumUnavailable || !activePage?.docPath) return;
    requestThumbnail(activePage.docPath, activePage.originalPage, 640);
  }, [isNative, pdfiumUnavailable, activePage, requestThumbnail]);

  // Add PDF files (native picker or browser input)
  const addPdfDocs = useCallback((newDocs: PdfDocItem[]) => {
    if (newDocs.length === 0) return;
    setDocs((prev) => [...prev, ...newDocs]);
    const newTiles = newDocs.flatMap(buildPagesForDoc);
    setPages((prev) => {
      const next = [...prev, ...newTiles];
      return next;
    });
    setActivePageId((prev) => prev ?? newTiles[0]?.id ?? null);
    setSelectedPageIds((prev) =>
      prev.size === 0 && newTiles[0] ? new Set([newTiles[0].id]) : prev
    );
    setValidationError(null);
  }, []);

  const handleBrowsePdfs = async () => {
    if (isNative && jettkitService.pickPdfFiles && jettkitService.inspectPath) {
      setIsLoadingFiles(true);
      setValidationError(null);
      try {
        const paths = await jettkitService.pickPdfFiles();
        if (paths.length === 0) return;
        const inspectedDocs: PdfDocItem[] = [];
        for (let i = 0; i < paths.length; i++) {
          const info = await jettkitService.inspectPath(paths[i]);
          inspectedDocs.push({
            id: info.id,
            name: info.name,
            path: info.path,
            sizeBytes: info.sizeBytes,
            pageCount: info.pageCount ?? 1,
            isEncrypted: info.isEncrypted ?? false,
            hasSignature: info.hasSignature ?? false,
            pdfWarnings: info.pdfWarnings,
            accent: DOC_ACCENTS[(docs.length + i) % DOC_ACCENTS.length],
          });
        }
        addPdfDocs(inspectedDocs);
      } catch (err) {
        setValidationError(err instanceof Error ? err.message : String(err));
      } finally {
        setIsLoadingFiles(false);
      }
      return;
    }
    pdfFileRef.current?.click();
  };

  const handleBrowseImages = async () => {
    if (isNative && jettkitService.pickImageFiles && jettkitService.inspectPath) {
      setIsLoadingFiles(true);
      setValidationError(null);
      try {
        const paths = await jettkitService.pickImageFiles();
        if (paths.length === 0) return;
        const loaded: PdfImageItem[] = [];
        for (const p of paths) {
          const info = await jettkitService.inspectPath(p);
          loaded.push({
            id: info.id,
            name: info.name,
            path: info.path,
            sizeBytes: info.sizeBytes,
            width: info.width,
            height: info.height,
          });
        }
        setImageItems((prev) => [...prev, ...loaded]);
      } catch (err) {
        setValidationError(err instanceof Error ? err.message : String(err));
      } finally {
        setIsLoadingFiles(false);
      }
      return;
    }
    imgFileRef.current?.click();
  };

  const handleBrowserPdfFiles = (files: FileList) => {
    const next: PdfDocItem[] = [];
    for (let i = 0; i < files.length; i++) {
      const f = files[i];
      if (!f.name.toLowerCase().endsWith(".pdf") && f.type !== "application/pdf") {
        setValidationError(`Unsupported file "${f.name}". Please add PDF documents only.`);
        return;
      }
      next.push({
        id: `pdf-${Date.now()}-${i}-${Math.random().toString(36).slice(2, 6)}`,
        name: f.name,
        path: (f as File & { path?: string }).path,
        sizeBytes: f.size || 2_100_000,
        pageCount: 4,
        accent: DOC_ACCENTS[(docs.length + i) % DOC_ACCENTS.length],
      });
    }
    addPdfDocs(next);
  };

  const handleBrowserImageFiles = (files: FileList) => {
    const next: PdfImageItem[] = [];
    for (let i = 0; i < files.length; i++) {
      const f = files[i];
      if (!/\.(png|jpe?g|webp)$/i.test(f.name) && !f.type.startsWith("image/")) {
        setValidationError(`Unsupported image "${f.name}". Use PNG, JPEG, or WebP.`);
        return;
      }
      next.push({
        id: `img-${Date.now()}-${i}`,
        name: f.name,
        path: (f as File & { path?: string }).path,
        sizeBytes: f.size || 850_000,
      });
    }
    setImageItems((prev) => [...prev, ...next]);
    setValidationError(null);
  };

  const handlePickOutputFolder = async () => {
    if (isNative && jettkitService.pickOutputFolder) {
      const picked = await jettkitService.pickOutputFolder(outputDir);
      if (picked) setOutputDir(picked);
    }
  };

  const handleLoadSamples = () => {
    setDocs(SAMPLE_DOCS);
    const tiles = SAMPLE_DOCS.flatMap(buildPagesForDoc);
    setPages(tiles);
    setUndoStack([]);
    setRedoStack([]);
    setActivePageId(tiles[0]?.id ?? null);
    setSelectedPageIds(tiles[0] ? new Set([tiles[0].id]) : new Set());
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
    setDocs((prev) => prev.filter((d) => d.id !== id));
    commitPageChange((prev) => prev.filter((p) => p.docId !== id));
  };

  // Multi-select click handler (Ctrl/Cmd toggle, Shift range)
  const handlePageClick = (tile: PdfPageTile, index: number, e: React.MouseEvent) => {
    setActivePageId(tile.id);
    if (e.shiftKey && lastClickedIdx !== null) {
      const lo = Math.min(lastClickedIdx, index);
      const hi = Math.max(lastClickedIdx, index);
      const rangeIds = pages.slice(lo, hi + 1).map((p) => p.id);
      setSelectedPageIds(new Set(rangeIds));
    } else if (e.ctrlKey || e.metaKey) {
      setSelectedPageIds((prev) => {
        const next = new Set(prev);
        if (next.has(tile.id)) {
          next.delete(tile.id);
        } else {
          next.add(tile.id);
        }
        return next;
      });
      setLastClickedIdx(index);
    } else {
      setSelectedPageIds(new Set([tile.id]));
      setLastClickedIdx(index);
    }
  };

  const rotateSelectedPages = (deltaDeg: 90 | 180 | 270) => {
    const targets =
      selectedPageIds.size > 0
        ? selectedPageIds
        : activePageId
          ? new Set([activePageId])
          : new Set<string>();
    if (targets.size === 0) return;
    setRotateAngle(deltaDeg);
    commitPageChange((prev) =>
      prev.map((p) =>
        targets.has(p.id)
          ? { ...p, rotation: (((p.rotation + deltaDeg) % 360) as 0 | 90 | 180 | 270) }
          : p
      )
    );
  };

  const deleteSelectedPages = () => {
    if (selectedPageIds.size === 0) return;
    if (selectedPageIds.size >= pages.length) {
      setValidationError("Cannot delete all pages. Keep at least 1 page.");
      return;
    }
    setValidationError(null);
    commitPageChange((prev) => prev.filter((p) => !selectedPageIds.has(p.id)));
    setSelectedPageIds(new Set());
  };

  const handlePageDrop = (targetPageId: string, transferredPageId?: string) => {
    const sourceId = transferredPageId || dragPageId;
    if (!sourceId || sourceId === targetPageId) {
      setDragPageId(null);
      return;
    }
    const fromIdx = pages.findIndex((p) => p.id === sourceId);
    const toIdx = pages.findIndex((p) => p.id === targetPageId);
    if (fromIdx === -1 || toIdx === -1) {
      setDragPageId(null);
      return;
    }
    commitPageChange((prev) => {
      const copy = [...prev];
      const [moved] = copy.splice(fromIdx, 1);
      copy.splice(toIdx, 0, moved);
      return copy;
    });
    setDragPageId(null);
  };

  // Latest completed compression job for before/after comparison
  const latestCompressJob = useMemo(
    () =>
      recentPdfJobs.find(
        (j) => j.operation === "pdf_compress" && j.status === "completed" && j.outputBytes
      ),
    [recentPdfJobs]
  );

  // Determine if submit is disabled
  const isImagesTab = tab === "images_to_pdf";
  const mergeDisabled = tab === "merge" && docs.length < 2;
  const pdfiumBlocked = isNative && tab === "pdf_to_images" && pdfiumUnavailable;
  const submitDisabled = isImagesTab
    ? imageItems.length === 0
    : docs.length === 0 || hasEncryptedDoc || mergeDisabled || pdfiumBlocked;

  const handleSubmit = () => {
    if (!outputDir.trim()) {
      setValidationError("Output folder cannot be empty.");
      return;
    }

    if (isImagesTab) {
      if (imageItems.length === 0) {
        setValidationError("Add at least one image (PNG, JPEG, or WebP).");
        return;
      }
      const primary = imageItems[0];
      const opts: PdfJobOptions = {
        mode: "images_to_pdf",
        outputDir: outputDir.trim(),
        outputName: outputName.trim() || "Images-Combined.pdf",
        mergePaths: imageItems.map((img) => img.path ?? img.name),
        pageSize: imgPageSize,
        orientation: imgOrientation,
        marginPt: imgMarginPt,
      };
      onEnqueuePdf({
        sourcePath: primary.path ?? primary.name,
        options: opts,
        summary: {
          title: opts.outputName ?? "Images-Combined.pdf",
          sourceName: primary.name,
          outputName: opts.outputName ?? "Images-Combined.pdf",
          totalBytes: imageItems.reduce((s, i) => s + i.sizeBytes, 0),
          fileCount: imageItems.length,
        },
      });
      setValidationError(null);
      return;
    }

    if (docs.length === 0) {
      setValidationError("Add at least one PDF document first.");
      return;
    }
    if (hasEncryptedDoc) {
      setValidationError(
        `Encrypted PDF "${encryptedDocs[0].name}" cannot be modified. Remove it to continue.`
      );
      return;
    }
    if (mergeDisabled) {
      setValidationError("Merge requires at least two PDF documents.");
      return;
    }

    const primaryDoc = docs[0];
    const primaryPages = pages.filter((p) => p.docId === primaryDoc.id);

    // Determine exact PdfOperationMode
    let mode: PdfOperationMode = "merge";
    if (tab === "merge") mode = "merge";
    else if (tab === "split") mode = "split";
    else if (tab === "compress") mode = "compress";
    else if (tab === "pdf_to_images") mode = "pdf_to_images";
    else if (tab === "organize") {
      // If any page has rotation and order unchanged, use rotate; otherwise reorder
      const hasRotation = primaryPages.some((p) => p.rotation !== 0);
      const isReordered =
        primaryPages.length !== primaryDoc.pageCount ||
        primaryPages.some((p, idx) => p.originalPage !== idx + 1);
      mode = hasRotation && !isReordered ? "rotate" : "reorder";
    }

    const selectedPrimaryNums = primaryPages
      .filter((p) => selectedPageIds.has(p.id))
      .map((p) => p.originalPage);

    const opts: PdfJobOptions = {
      mode,
      outputDir: outputDir.trim(),
      outputName: outputName.trim() || undefined,
      outputPrefix: outputName.trim().replace(/\.pdf$/i, "") || undefined,
      mergePaths: mode === "merge" ? docs.map((d) => d.path ?? d.name) : undefined,
      splitMode: mode === "split" ? splitMode : undefined,
      pageRanges:
        mode === "split" || mode === "pdf_to_images"
          ? pageRanges.trim() || undefined
          : mode === "rotate" && selectedPrimaryNums.length > 0
            ? selectedPrimaryNums.join(",")
            : undefined,
      pageOrder: mode === "reorder" ? primaryPages.map((p) => p.originalPage) : undefined,
      rotateAngle: mode === "rotate" ? rotateAngle : undefined,
      imageFormat: mode === "pdf_to_images" ? exportImageFormat : undefined,
      dpi: mode === "pdf_to_images" ? exportDpi : undefined,
      quality: mode === "pdf_to_images" ? exportQuality : undefined,
      compressionPreset: mode === "compress" ? compressionPreset : undefined,
      keepSourceIfLarger: mode === "compress" ? keepSourceIfLarger : undefined,
    };

    setValidationError(null);
    onEnqueuePdf({
      sourcePath: primaryDoc.path ?? primaryDoc.name,
      options: opts,
      summary: {
        title: opts.outputName ?? primaryDoc.name,
        sourceName: primaryDoc.name,
        outputName: opts.outputName ?? primaryDoc.name,
        totalBytes,
        fileCount: docs.length,
      },
    });
  };

  const actionLabel =
    tab === "merge"
      ? "Merge PDFs"
      : tab === "organize"
        ? "Save organized PDF"
        : tab === "split"
          ? "Split PDF"
          : tab === "compress"
            ? "Compress PDF"
            : tab === "pdf_to_images"
              ? "Export pages to images"
              : "Create PDF from images";

  const estimatedCompBytes = estimateCompressedBytes(totalBytes, compressionPreset);
  const estimatedSavingsPct =
    totalBytes > 0 ? Math.max(0, ((totalBytes - estimatedCompBytes) / totalBytes) * 100) : 0;

  return (
    <div className="space-y-4">
      <input
        ref={pdfFileRef}
        type="file"
        accept="application/pdf,.pdf"
        multiple
        className="hidden"
        onChange={(e) => {
          if (e.target.files?.length) handleBrowserPdfFiles(e.target.files);
          e.target.value = "";
        }}
      />
      <input
        ref={imgFileRef}
        type="file"
        accept="image/png,image/jpeg,image/webp,.png,.jpg,.jpeg,.webp"
        multiple
        className="hidden"
        onChange={(e) => {
          if (e.target.files?.length) handleBrowserImageFiles(e.target.files);
          e.target.value = "";
        }}
      />

      {/* Operation Tabs (always accessible so user can start Images -> PDF directly) */}
      <div
        role="tablist"
        aria-label="PDF operations"
        className="studio-card grid grid-cols-3 gap-1 rounded-[16px] p-1.5 sm:grid-cols-6"
      >
        {(
          [
            ["merge", "Merge", Layers],
            ["organize", "Organize", RotateCw],
            ["split", "Split", Scissors],
            ["compress", "Compress", Minimize2],
            ["pdf_to_images", "PDF → Img", FileImage],
            ["images_to_pdf", "Img → PDF", ImagePlus],
          ] as const
        ).map(([id, label, Icon]) => {
          const active = tab === id;
          return (
            <button
              key={id}
              role="tab"
              type="button"
              aria-selected={active}
              onClick={() => {
                setTab(id);
                setValidationError(null);
              }}
              className={`inline-flex h-9 cursor-pointer items-center justify-center gap-1.5 rounded-[10px] px-2.5 text-[13px] transition-colors ${
                active
                  ? "bg-[var(--accent-primary)] font-semibold text-[var(--accent-primary-fg)]"
                  : "font-medium text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
              }`}
            >
              <Icon className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
              <span className="truncate">{label}</span>
            </button>
          );
        })}
      </div>

      {/* Empty state for PDF tabs */}
      {!isImagesTab && docs.length === 0 ? (
        <section
          onDragOver={(e) => {
            e.preventDefault();
            setIsDragging(true);
          }}
          onDragLeave={() => setIsDragging(false)}
          onDrop={(e) => {
            e.preventDefault();
            setIsDragging(false);
            if (e.dataTransfer.files?.length) handleBrowserPdfFiles(e.dataTransfer.files);
          }}
          className={`studio-banner-pdf flex min-h-[320px] flex-col items-center justify-center rounded-[24px] p-8 text-center transition-all ${
            isDragging ? "ring-2 ring-rose-500 ring-offset-2 ring-offset-[var(--bg-canvas)]" : ""
          }`}
        >
          <img
            src={pdfGlassIcon}
            alt=""
            aria-hidden="true"
            className="h-20 w-20 select-none object-contain drop-shadow-[0_12px_20px_rgba(244,63,94,0.18)]"
          />
          <h2 className="mt-4 text-[22px] font-bold tracking-tight text-[var(--text-primary)]">
            Drop PDF documents to organize
          </h2>
          <p className="mt-1.5 max-w-md text-[14px] text-[var(--text-secondary)]">
            Merge PDFs, reorder or rotate pages, split ranges, compress without rasterizing text, or export to images locally.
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
              disabled={isLoadingFiles}
              onClick={handleBrowsePdfs}
              className="inline-flex h-11 cursor-pointer items-center gap-2 rounded-[12px] bg-[var(--accent-primary)] px-5 text-[14px] font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90 disabled:opacity-50"
            >
              <Upload className="h-4 w-4" aria-hidden="true" />
              <span>{isLoadingFiles ? "Inspecting..." : "Browse PDFs"}</span>
            </button>
            {!isNative && (
              <button
                type="button"
                onClick={handleLoadSamples}
                className="inline-flex h-11 cursor-pointer items-center gap-2 rounded-[12px] border border-[var(--border-strong)] bg-[var(--bg-surface)] px-5 text-[14px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-elevated)]"
              >
                <Sparkles className="h-4 w-4 text-rose-500" aria-hidden="true" />
                <span>Load sample PDFs (Demo)</span>
              </button>
            )}
          </div>
        </section>
      ) : isImagesTab ? (
        /* Images -> PDF Workspace */
        <div className="grid grid-cols-1 gap-4 min-[880px]:grid-cols-[minmax(0,1fr)_350px]">
          <div className="studio-card space-y-3 rounded-[20px] p-4">
            <div className="flex items-center justify-between gap-2">
              <div>
                <h2 className="text-[16px] font-bold text-[var(--text-primary)]">
                  Images to PDF ({imageItems.length})
                </h2>
                <p className="text-[12px] text-[var(--text-secondary)]">
                  Combine PNG, JPEG, or WebP images into a single PDF document.
                </p>
              </div>
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  onClick={handleBrowseImages}
                  className="inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-[10px] bg-[var(--accent-primary)] px-3 text-[13px] font-semibold text-[var(--accent-primary-fg)]"
                >
                  <Plus className="h-4 w-4" aria-hidden="true" />
                  <span>Add images</span>
                </button>
                {imageItems.length > 0 && (
                  <button
                    type="button"
                    onClick={() => setImageItems([])}
                    className="inline-flex h-9 cursor-pointer items-center gap-1 rounded-[10px] border border-[var(--border-subtle)] px-2.5 text-[12px] text-[var(--text-secondary)] hover:text-rose-600"
                  >
                    <Trash2 className="h-3.5 w-3.5" aria-hidden="true" />
                    <span>Clear</span>
                  </button>
                )}
              </div>
            </div>

            {imageItems.length === 0 ? (
              <div className="flex min-h-[220px] flex-col items-center justify-center rounded-[14px] border border-dashed border-[var(--border-strong)] bg-[var(--bg-canvas)]/60 p-6 text-center">
                <ImagePlus className="h-8 w-8 text-[var(--text-muted)]" aria-hidden="true" />
                <p className="mt-2 text-[14px] font-medium text-[var(--text-primary)]">
                  No images selected yet
                </p>
                <p className="mt-1 text-[12px] text-[var(--text-secondary)]">
                  Click "Add images" to pick PNG, JPEG, or WebP files.
                </p>
              </div>
            ) : (
              <div className="space-y-2">
                {imageItems.map((img, idx) => (
                  <div
                    key={img.id}
                    className="flex items-center justify-between gap-2 rounded-[12px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3 py-2"
                  >
                    <div className="flex min-w-0 items-center gap-2.5">
                      <span className="w-5 text-center text-[11px] font-semibold text-[var(--text-muted)]">
                        {idx + 1}
                      </span>
                      <FileImage className="h-4 w-4 shrink-0 text-rose-500" aria-hidden="true" />
                      <span className="truncate text-[13px] font-medium text-[var(--text-primary)]">
                        {img.name}
                      </span>
                      <span className="shrink-0 text-[11px] text-[var(--text-muted)]">
                        {formatBytes(img.sizeBytes)}
                        {img.width && img.height ? ` · ${img.width}×${img.height}` : ""}
                      </span>
                    </div>
                    <div className="flex shrink-0 items-center gap-1">
                      <button
                        type="button"
                        disabled={idx === 0}
                        onClick={() =>
                          setImageItems((prev) => {
                            const copy = [...prev];
                            const [m] = copy.splice(idx, 1);
                            copy.splice(idx - 1, 0, m);
                            return copy;
                          })
                        }
                        aria-label={`Move ${img.name} up`}
                        className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-[var(--border-subtle)] text-[var(--text-secondary)] disabled:opacity-35"
                      >
                        <ArrowUp className="h-3.5 w-3.5" aria-hidden="true" />
                      </button>
                      <button
                        type="button"
                        disabled={idx === imageItems.length - 1}
                        onClick={() =>
                          setImageItems((prev) => {
                            const copy = [...prev];
                            const [m] = copy.splice(idx, 1);
                            copy.splice(idx + 1, 0, m);
                            return copy;
                          })
                        }
                        aria-label={`Move ${img.name} down`}
                        className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-[var(--border-subtle)] text-[var(--text-secondary)] disabled:opacity-35"
                      >
                        <ArrowDown className="h-3.5 w-3.5" aria-hidden="true" />
                      </button>
                      <button
                        type="button"
                        onClick={() => setImageItems((prev) => prev.filter((x) => x.id !== img.id))}
                        aria-label={`Remove ${img.name}`}
                        className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md text-[var(--text-muted)] hover:text-rose-600"
                      >
                        <Trash2 className="h-3.5 w-3.5" aria-hidden="true" />
                      </button>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>

          {/* Right Output Panel for Images -> PDF */}
          <aside className="studio-card flex flex-col justify-between gap-4 rounded-[20px] p-5">
            <div className="space-y-3.5">
              <div>
                <label htmlFor="img-pdf-name" className="text-[13px] font-medium text-[var(--text-secondary)]">
                  Output PDF name
                </label>
                <input
                  id="img-pdf-name"
                  type="text"
                  value={outputName}
                  onChange={(e) => setOutputName(e.target.value)}
                  className="mt-1 w-full rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3 py-2 text-[13px] text-[var(--text-primary)]"
                />
              </div>

              <div className="flex items-center justify-between gap-3">
                <label htmlFor="img-page-size" className="text-[13px] font-medium text-[var(--text-secondary)]">
                  Page size
                </label>
                <GlassSelect
                  id="img-page-size"
                  ariaLabel="Page size"
                  value={imgPageSize}
                  onChange={(v) => setImgPageSize(v)}
                  className="w-40"
                  align="right"
                  options={[
                    { value: "auto", label: "Auto (Fit image)" },
                    { value: "a4", label: "A4" },
                    { value: "letter", label: "US Letter" },
                  ]}
                />
              </div>

              <div className="flex items-center justify-between gap-3">
                <label htmlFor="img-orient" className="text-[13px] font-medium text-[var(--text-secondary)]">
                  Orientation
                </label>
                <GlassSelect
                  id="img-orient"
                  ariaLabel="Orientation"
                  value={imgOrientation}
                  onChange={(v) => setImgOrientation(v)}
                  className="w-40"
                  align="right"
                  options={[
                    { value: "auto", label: "Auto" },
                    { value: "portrait", label: "Portrait" },
                    { value: "landscape", label: "Landscape" },
                  ]}
                />
              </div>

              <div className="flex items-center justify-between gap-3">
                <label htmlFor="img-margin" className="text-[13px] font-medium text-[var(--text-secondary)]">
                  Margin (pt)
                </label>
                <input
                  id="img-margin"
                  type="number"
                  min={0}
                  max={144}
                  value={imgMarginPt}
                  onChange={(e) => setImgMarginPt(Math.max(0, Number(e.target.value) || 0))}
                  className="w-24 rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2.5 py-1.5 text-right text-[13px] text-[var(--text-primary)]"
                />
              </div>

              <div>
                <label htmlFor="img-pdf-dir" className="text-[13px] font-medium text-[var(--text-secondary)]">
                  Output folder
                </label>
                <div className="mt-1 flex items-center gap-1.5 rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2.5 py-1.5">
                  <button
                    type="button"
                    onClick={handlePickOutputFolder}
                    aria-label="Choose output folder"
                    className="cursor-pointer text-[var(--text-muted)] hover:text-[var(--text-primary)]"
                  >
                    <FolderOpen className="h-4 w-4 shrink-0" aria-hidden="true" />
                  </button>
                  <input
                    id="img-pdf-dir"
                    type="text"
                    value={outputDir}
                    onChange={(e) => setOutputDir(e.target.value)}
                    className="w-full bg-transparent text-[12px] text-[var(--text-primary)] focus:outline-none"
                  />
                </div>
              </div>

              {validationError && (
                <p role="alert" className="rounded-[10px] border border-rose-500/30 bg-rose-500/10 px-3 py-2 text-[12px] text-rose-700 dark:text-rose-200">
                  {validationError}
                </p>
              )}
            </div>

            <button
              type="button"
              disabled={submitDisabled}
              onClick={handleSubmit}
              className="inline-flex h-11 w-full cursor-pointer items-center justify-center gap-2 rounded-[12px] bg-[var(--accent-primary)] px-4 text-[14px] font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-45"
            >
              <ImagePlus className="h-4 w-4" aria-hidden="true" />
              <span>{actionLabel}</span>
            </button>
          </aside>
        </div>
      ) : (
        /* Main PDF Workspace */
        <>
          {/* Compact Document Header Bar */}
          <section className="studio-banner-pdf flex flex-wrap items-center justify-between gap-3 rounded-[18px] px-4 py-3">
            <div className="flex min-w-0 items-center gap-3">
              <img
                src={pdfGlassIcon}
                alt=""
                aria-hidden="true"
                className="h-11 w-11 shrink-0 select-none object-contain"
              />
              <div className="min-w-0">
                <h2 className="truncate text-[17px] font-bold tracking-tight text-[var(--text-primary)]">
                  {docs.length} {docs.length === 1 ? "document" : "documents"} · {totalPages} pages
                </h2>
                <p className="text-[12px] text-[var(--text-secondary)]">
                  {formatBytes(totalBytes)} total
                  {isNative && pdfiumUnavailable
                    ? " · Structural engine active (pdfium.dll not detected for raster preview)"
                    : ""}
                </p>
              </div>
            </div>

            <div className="flex shrink-0 items-center gap-2">
              <button
                type="button"
                onClick={handleBrowsePdfs}
                className="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-[9px] bg-[var(--accent-primary)] px-3 text-[12px] font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90"
              >
                <Plus className="h-3.5 w-3.5" aria-hidden="true" />
                <span>Add PDFs</span>
              </button>
              <button
                type="button"
                onClick={() => {
                  setDocs([]);
                  setPages([]);
                  setUndoStack([]);
                  setRedoStack([]);
                  setSelectedPageIds(new Set());
                  setActivePageId(null);
                }}
                className="inline-flex h-8 cursor-pointer items-center gap-1 rounded-[9px] border border-[var(--border-subtle)] bg-[var(--bg-surface)]/90 px-2.5 text-[12px] font-medium text-[var(--text-secondary)] hover:bg-rose-500/10 hover:text-rose-600"
              >
                <Trash2 className="h-3.5 w-3.5" aria-hidden="true" />
                <span>Clear</span>
              </button>
            </div>
          </section>

          {/* Encrypted PDF Rejection Banner */}
          {hasEncryptedDoc && (
            <div
              role="alert"
              className="flex items-start gap-2.5 rounded-[14px] border border-rose-500/40 bg-rose-500/12 px-4 py-3 text-[13px] text-rose-800 dark:text-rose-200"
            >
              <Lock className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
              <div>
                <p className="font-semibold">
                  Encrypted PDF cannot be modified ({encryptedDocs.map((d) => d.name).join(", ")})
                </p>
                <p className="mt-0.5 text-[12px] opacity-90">
                  JettKit v1.0 menolak modifikasi PDF terenkripsi/berkata sandi untuk menjaga integritas file. Hapus file terenkripsi dari daftar untuk melanjutkan.
                </p>
              </div>
            </div>
          )}

          {/* Sensitive Document Features Warning Banner */}
          {allWarnings.length > 0 && (
            <div
              role="status"
              className="flex items-start gap-2.5 rounded-[14px] border border-amber-500/35 bg-amber-500/10 px-4 py-2.5 text-[12px] text-amber-900 dark:text-amber-200"
            >
              <ShieldAlert className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
              <div className="space-y-0.5">
                <p className="font-semibold">Sensitive document features detected</p>
                {allWarnings.map((w, idx) => (
                  <p key={idx} className="opacity-90">
                    • {w}
                  </p>
                ))}
              </div>
            </div>
          )}

          {/* Main 2-Column Desktop Workspace */}
          <div className="grid grid-cols-1 gap-4 min-[880px]:grid-cols-[minmax(0,1fr)_350px]">
            {/* Left: Document List (for Merge) + Virtualized Thumbnail Grid + Zoom Preview */}
            <div className="space-y-3">
              {/* Document Order Strip (compact) */}
              <div className="studio-card rounded-[16px] p-3">
                <div className="mb-2 flex items-center justify-between">
                  <span className="text-[12px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
                    Documents ({docs.length})
                  </span>
                  <span className="text-[11px] text-[var(--text-muted)]">
                    Drag or use arrows to reorder
                  </span>
                </div>
                <div className="space-y-1.5">
                  {docs.map((doc, docIdx) => (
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
                      className="flex items-center justify-between gap-2 rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)]/70 px-2.5 py-1.5"
                    >
                      <div className="flex min-w-0 items-center gap-2">
                        <GripVertical className="h-3.5 w-3.5 shrink-0 cursor-grab text-[var(--text-muted)]" />
                        <FileText className="h-3.5 w-3.5 shrink-0 text-rose-500" />
                        <span className="truncate text-[13px] font-medium text-[var(--text-primary)]">
                          {doc.name}
                        </span>
                        <span className="shrink-0 text-[11px] text-[var(--text-muted)]">
                          {doc.pageCount}p · {formatBytes(doc.sizeBytes)}
                        </span>
                        {doc.isEncrypted && (
                          <span className="rounded bg-rose-500/15 px-1.5 py-0.5 text-[10px] font-semibold text-rose-600 dark:text-rose-300">
                            Encrypted
                          </span>
                        )}
                      </div>
                      <div className="flex shrink-0 items-center gap-1">
                        <button
                          type="button"
                          disabled={docIdx === 0}
                          onClick={() => moveDoc(docIdx, -1)}
                          aria-label={`Move ${doc.name} up`}
                          className="inline-flex h-6 w-6 cursor-pointer items-center justify-center rounded border border-[var(--border-subtle)] text-[var(--text-secondary)] disabled:opacity-30"
                        >
                          <ArrowUp className="h-3 w-3" />
                        </button>
                        <button
                          type="button"
                          disabled={docIdx === docs.length - 1}
                          onClick={() => moveDoc(docIdx, 1)}
                          aria-label={`Move ${doc.name} down`}
                          className="inline-flex h-6 w-6 cursor-pointer items-center justify-center rounded border border-[var(--border-subtle)] text-[var(--text-secondary)] disabled:opacity-30"
                        >
                          <ArrowDown className="h-3 w-3" />
                        </button>
                        <button
                          type="button"
                          onClick={() => removeDoc(doc.id)}
                          aria-label={`Remove ${doc.name}`}
                          className="inline-flex h-6 w-6 cursor-pointer items-center justify-center rounded text-[var(--text-muted)] hover:text-rose-600"
                        >
                          <Trash2 className="h-3 w-3" />
                        </button>
                      </div>
                    </div>
                  ))}
                </div>
              </div>

              {/* Contextual Page Toolbar + Virtualized Thumbnail Grid */}
              <div className="studio-card rounded-[16px] p-3">
                <div className="mb-2.5 flex flex-wrap items-center justify-between gap-2 border-b border-[var(--border-subtle)] pb-2">
                  <div className="flex flex-wrap items-center gap-1.5">
                    <span className="text-[12px] font-semibold text-[var(--text-primary)]">
                      {selectedPageIds.size} selected
                    </span>
                    <button
                      type="button"
                      onClick={() => setSelectedPageIds(new Set(pages.map((p) => p.id)))}
                      className="cursor-pointer rounded px-1.5 py-0.5 text-[11px] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
                    >
                      Select all
                    </button>
                    <button
                      type="button"
                      onClick={() => setSelectedPageIds(new Set())}
                      className="cursor-pointer rounded px-1.5 py-0.5 text-[11px] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
                    >
                      None
                    </button>
                  </div>

                  <div className="flex flex-wrap items-center gap-1">
                    <button
                      type="button"
                      disabled={activePageIndex <= 0}
                      onClick={() => moveActivePage(-1)}
                      aria-label="Move active page left"
                      title="Move page earlier (Alt+Left)"
                      className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)] disabled:opacity-30"
                    >
                      <ChevronLeft className="h-3.5 w-3.5" aria-hidden="true" />
                    </button>
                    <button
                      type="button"
                      disabled={activePageIndex < 0 || activePageIndex >= pages.length - 1}
                      onClick={() => moveActivePage(1)}
                      aria-label="Move active page right"
                      title="Move page later (Alt+Right)"
                      className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)] disabled:opacity-30"
                    >
                      <ChevronRight className="h-3.5 w-3.5" aria-hidden="true" />
                    </button>
                    <span className="mx-0.5 h-4 w-px bg-[var(--border-subtle)]" />
                    {([90, 180, 270] as const).map((deg) => (
                      <button
                        key={deg}
                        type="button"
                        onClick={() => rotateSelectedPages(deg)}
                        title={`Rotate selected pages ${deg}° clockwise`}
                        className="inline-flex h-7 cursor-pointer items-center gap-1 rounded-md border border-[var(--border-subtle)] px-2 text-[11px] font-medium text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                      >
                        <RotateCw className="h-3 w-3" aria-hidden="true" />
                        <span>{deg}°</span>
                      </button>
                    ))}
                    <button
                      type="button"
                      disabled={selectedPageIds.size === 0}
                      onClick={deleteSelectedPages}
                      title="Delete selected pages"
                      className="inline-flex h-7 cursor-pointer items-center gap-1 rounded-md border border-[var(--border-subtle)] px-2 text-[11px] font-medium text-rose-600 hover:bg-rose-500/10 disabled:opacity-35 dark:text-rose-300"
                    >
                      <Trash2 className="h-3 w-3" aria-hidden="true" />
                    </button>
                    <span className="mx-0.5 h-4 w-px bg-[var(--border-subtle)]" />
                    <button
                      type="button"
                      disabled={undoStack.length === 0}
                      onClick={handleUndo}
                      aria-label="Undo page change"
                      title="Undo (Ctrl+Z)"
                      className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] disabled:opacity-30"
                    >
                      <Undo2 className="h-3.5 w-3.5" />
                    </button>
                    <button
                      type="button"
                      disabled={redoStack.length === 0}
                      onClick={handleRedo}
                      aria-label="Redo page change"
                      title="Redo (Ctrl+Y)"
                      className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] disabled:opacity-30"
                    >
                      <Redo2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                </div>

                {/* Virtualized Scrollable Thumbnail Grid */}
                <div
                  ref={gridScrollRef}
                  onScroll={(e) => setScrollTop(e.currentTarget.scrollTop)}
                  style={{ maxHeight: VIEWPORT_HEIGHT_PX }}
                  className="overflow-y-auto pr-1"
                >
                  <div
                    style={{
                      height: totalRows * ROW_HEIGHT_PX,
                      position: "relative",
                    }}
                  >
                    <div
                      style={{
                        transform: `translateY(${startRow * ROW_HEIGHT_PX}px)`,
                      }}
                      className="grid grid-cols-3 gap-2.5 sm:grid-cols-4 md:grid-cols-5"
                    >
                      {visiblePages.map((tile, localIdx) => {
                        const globalIdx = visibleStartIdx + localIdx;
                        const isSelected = selectedPageIds.has(tile.id);
                        const isActive = activePage?.id === tile.id;
                        const thumbUrl = tile.docPath
                          ? thumbMap[`${tile.docPath}#${tile.originalPage}#220`]
                          : undefined;

                        return (
                          <button
                            key={tile.id}
                            type="button"
                            draggable
                            onDragStart={(e) => {
                              setDragPageId(tile.id);
                              e.dataTransfer.effectAllowed = "move";
                              e.dataTransfer.setData("text/plain", tile.id);
                            }}
                            onDragOver={(e) => {
                              e.preventDefault();
                              e.dataTransfer.dropEffect = "move";
                            }}
                            onDragEnd={() => setDragPageId(null)}
                            onDrop={(e) => {
                              e.preventDefault();
                              const transferred = e.dataTransfer.getData("text/plain");
                              handlePageDrop(tile.id, transferred || undefined);
                            }}
                            onClick={(e) => handlePageClick(tile, globalIdx, e)}
                            style={{ height: ROW_HEIGHT_PX - 12 }}
                            className={`relative flex cursor-pointer flex-col items-center justify-center overflow-hidden rounded-[10px] border p-1.5 text-center transition-all ${
                              isSelected
                                ? "border-rose-500 ring-2 ring-rose-500/35"
                                : isActive
                                  ? "border-[var(--accent-primary)]"
                                  : "border-[var(--border-subtle)] hover:border-[var(--border-strong)]"
                            } ${thumbUrl ? "bg-[var(--bg-canvas)]" : `bg-gradient-to-br ${tile.accent}`}`}
                          >
                            {thumbUrl ? (
                              <img
                                src={thumbUrl}
                                alt={`${tile.docName} page ${tile.originalPage}`}
                                style={{ transform: `rotate(${tile.rotation}deg)` }}
                                className="h-full w-full object-contain transition-transform"
                              />
                            ) : (
                              <div
                                style={{ transform: `rotate(${tile.rotation}deg)` }}
                                className="flex flex-col items-center justify-center transition-transform"
                              >
                                <FileText className="h-5 w-5 text-[var(--text-primary)] opacity-70" />
                                <span className="mt-1 text-[11px] font-medium text-[var(--text-primary)]">
                                  P.{tile.originalPage}
                                </span>
                              </div>
                            )}

                            {tile.rotation !== 0 && (
                              <span className="absolute left-1 top-1 rounded bg-black/60 px-1 py-0.5 text-[9px] font-semibold text-white">
                                {tile.rotation}°
                              </span>
                            )}
                            <span className="absolute bottom-1 right-1 rounded bg-black/60 px-1.5 py-0.5 text-[10px] font-semibold text-white">
                              {globalIdx + 1}
                            </span>
                          </button>
                        );
                      })}
                    </div>
                  </div>
                </div>
                <p className="mt-2 text-[11px] text-[var(--text-muted)]">
                  Tip: Ctrl+Click to multi-select, Shift+Click for range, drag thumbnails or press Alt+Left/Right to reorder.
                </p>
              </div>

              {/* Zoom Preview Panel */}
              {activePage && (
                <div className="studio-card rounded-[16px] p-3.5">
                  <div className="mb-2.5 flex flex-wrap items-center justify-between gap-2">
                    <div className="flex items-center gap-1.5">
                      <button
                        type="button"
                        disabled={activePageIndex <= 0}
                        onClick={() => {
                          const prev = pages[activePageIndex - 1];
                          if (prev) {
                            setActivePageId(prev.id);
                            setSelectedPageIds(new Set([prev.id]));
                          }
                        }}
                        aria-label="Previous page"
                        className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-[var(--border-subtle)] text-[var(--text-secondary)] disabled:opacity-35"
                      >
                        <ChevronLeft className="h-4 w-4" />
                      </button>
                      <button
                        type="button"
                        disabled={activePageIndex >= pages.length - 1}
                        onClick={() => {
                          const next = pages[activePageIndex + 1];
                          if (next) {
                            setActivePageId(next.id);
                            setSelectedPageIds(new Set([next.id]));
                          }
                        }}
                        aria-label="Next page"
                        className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-[var(--border-subtle)] text-[var(--text-secondary)] disabled:opacity-35"
                      >
                        <ChevronRight className="h-4 w-4" />
                      </button>
                      <span className="text-[12px] font-semibold text-[var(--text-primary)]">
                        {activePageIndex + 1} / {pages.length}
                      </span>
                      <span className="truncate text-[12px] text-[var(--text-muted)]">
                        · {activePage.docName} (orig p.{activePage.originalPage})
                      </span>
                    </div>

                    <div className="flex items-center gap-1">
                      <button
                        type="button"
                        onClick={() => setZoomPct((z) => Math.max(50, z - 25))}
                        aria-label="Zoom out preview"
                        className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-[var(--border-subtle)] text-[var(--text-secondary)]"
                      >
                        <ZoomOut className="h-3.5 w-3.5" />
                      </button>
                      <span className="w-10 text-center text-[11px] font-medium text-[var(--text-secondary)]">
                        {zoomPct}%
                      </span>
                      <button
                        type="button"
                        onClick={() => setZoomPct((z) => Math.min(200, z + 25))}
                        aria-label="Zoom in preview"
                        className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-[var(--border-subtle)] text-[var(--text-secondary)]"
                      >
                        <ZoomIn className="h-3.5 w-3.5" />
                      </button>
                    </div>
                  </div>

                  <div className="flex h-48 items-center justify-center overflow-auto rounded-[12px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] p-4">
                    {activePage.docPath &&
                    thumbMap[`${activePage.docPath}#${activePage.originalPage}#640`] ? (
                      <img
                        src={thumbMap[`${activePage.docPath}#${activePage.originalPage}#640`]}
                        alt={`Preview ${activePage.docName} page ${activePage.originalPage}`}
                        style={{
                          transform: `scale(${zoomPct / 100}) rotate(${activePage.rotation}deg)`,
                        }}
                        className="max-h-full max-w-full object-contain transition-transform"
                      />
                    ) : (
                      <div
                        style={{
                          transform: `scale(${zoomPct / 100}) rotate(${activePage.rotation}deg)`,
                        }}
                        className={`flex h-36 w-56 flex-col items-center justify-center rounded-[10px] border border-[var(--border-subtle)] bg-gradient-to-br p-4 text-center transition-transform ${activePage.accent}`}
                      >
                        <FileText className="h-7 w-7 text-[var(--text-primary)] opacity-80" />
                        <p className="mt-1.5 truncate text-[13px] font-bold text-[var(--text-primary)]">
                          {activePage.docName}
                        </p>
                        <p className="text-[11px] text-[var(--text-secondary)]">
                          Page {activePage.originalPage}
                          {isNative && pdfiumUnavailable
                            ? " · pdfium.dll unavailable"
                            : isNative
                              ? " · Structural preview"
                              : " · Demo preview"}
                        </p>
                      </div>
                    )}
                  </div>
                </div>
              )}
            </div>

            {/* Right: Contextual Output & Options Panel */}
            <aside className="studio-card flex flex-col justify-between gap-4 rounded-[20px] p-5">
              <div className="space-y-3.5">
                {/* Output Name / Prefix */}
                <div>
                  <label htmlFor="pdf-out-name" className="text-[13px] font-medium text-[var(--text-secondary)]">
                    {tab === "split" || tab === "pdf_to_images" ? "Output prefix" : "Output filename"}
                  </label>
                  <input
                    id="pdf-out-name"
                    type="text"
                    value={outputName}
                    onChange={(e) => setOutputName(e.target.value)}
                    className="mt-1 w-full rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3 py-2 text-[13px] text-[var(--text-primary)]"
                  />
                </div>

                {/* Split-specific controls */}
                {tab === "split" && (
                  <>
                    <div className="flex items-center justify-between gap-3">
                      <label htmlFor="pdf-split-mode" className="text-[13px] font-medium text-[var(--text-secondary)]">
                        Split mode
                      </label>
                      <GlassSelect
                        id="pdf-split-mode"
                        ariaLabel="Split mode"
                        value={splitMode}
                        onChange={(v) => setSplitMode(v)}
                        className="w-40"
                        align="right"
                        options={[
                          { value: "range", label: "Extract range" },
                          { value: "per_page", label: "Per page files" },
                        ]}
                      />
                    </div>
                    <div>
                      <label htmlFor="pdf-ranges" className="text-[13px] font-medium text-[var(--text-secondary)]">
                        Page ranges (e.g. 1-3, 5)
                      </label>
                      <input
                        id="pdf-ranges"
                        type="text"
                        value={pageRanges}
                        onChange={(e) => setPageRanges(e.target.value)}
                        placeholder="1-3, 5, 8-10"
                        className="mt-1 w-full rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3 py-2 text-[13px] text-[var(--text-primary)]"
                      />
                    </div>
                  </>
                )}

                {/* Compress-specific controls + Before/After Size Comparison */}
                {tab === "compress" && (
                  <>
                    <div className="flex items-center justify-between gap-3">
                      <label htmlFor="pdf-comp-preset" className="text-[13px] font-medium text-[var(--text-secondary)]">
                        Preset
                      </label>
                      <GlassSelect
                        id="pdf-comp-preset"
                        ariaLabel="Compression preset"
                        value={compressionPreset}
                        onChange={(v) => setCompressionPreset(v)}
                        className="w-44"
                        align="right"
                        options={[
                          { value: "low", label: "Low (High Quality)" },
                          { value: "balanced", label: "Balanced" },
                          { value: "high", label: "High (Smallest)" },
                        ]}
                      />
                    </div>

                    <label className="flex cursor-pointer items-center gap-2 text-[12px] text-[var(--text-secondary)]">
                      <input
                        type="checkbox"
                        checked={keepSourceIfLarger}
                        onChange={(e) => setKeepSourceIfLarger(e.target.checked)}
                        className="rounded border-[var(--border-strong)]"
                      />
                      <span>Keep original copy if compressed result is larger</span>
                    </label>

                    {/* Before vs After Size Comparison */}
                    <div className="rounded-[12px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] p-3 text-[12px]">
                      <div className="flex items-center justify-between text-[var(--text-secondary)]">
                        <span>Source size</span>
                        <span className="font-semibold text-[var(--text-primary)]">
                          {formatBytes(totalBytes)}
                        </span>
                      </div>
                      <div className="mt-1 flex items-center justify-between text-[var(--text-secondary)]">
                        <span>Estimated output</span>
                        <span className="font-semibold text-emerald-600 dark:text-emerald-400">
                          ~{formatBytes(estimatedCompBytes)} (-{estimatedSavingsPct.toFixed(0)}%)
                        </span>
                      </div>
                      {latestCompressJob && latestCompressJob.outputBytes && (
                        <div className="mt-2 border-t border-[var(--border-subtle)] pt-2 text-[11px]">
                          <p className="font-semibold text-[var(--text-primary)]">
                            Last result: {latestCompressJob.outputName}
                          </p>
                          <p className="text-[var(--text-secondary)]">
                            {formatBytes(latestCompressJob.inputBytes)} →{" "}
                            {formatBytes(latestCompressJob.outputBytes)} (
                            {Math.max(
                              0,
                              ((latestCompressJob.inputBytes - latestCompressJob.outputBytes) /
                                Math.max(1, latestCompressJob.inputBytes)) *
                                100
                            ).toFixed(1)}
                            % saved)
                          </p>
                        </div>
                      )}
                    </div>
                  </>
                )}

                {/* PDF -> Images controls */}
                {tab === "pdf_to_images" && (
                  <>
                    <div className="flex items-center justify-between gap-3">
                      <label htmlFor="pdf-exp-fmt" className="text-[13px] font-medium text-[var(--text-secondary)]">
                        Image format
                      </label>
                      <GlassSelect
                        id="pdf-exp-fmt"
                        ariaLabel="Image format"
                        value={exportImageFormat}
                        onChange={(v) => setExportImageFormat(v)}
                        className="w-36"
                        align="right"
                        options={[
                          { value: "png", label: "PNG" },
                          { value: "jpeg", label: "JPEG" },
                          { value: "webp", label: "WebP" },
                        ]}
                      />
                    </div>
                    <div className="flex items-center justify-between gap-3">
                      <label htmlFor="pdf-exp-dpi" className="text-[13px] font-medium text-[var(--text-secondary)]">
                        Resolution (DPI)
                      </label>
                      <GlassSelect
                        id="pdf-exp-dpi"
                        ariaLabel="DPI"
                        value={String(exportDpi)}
                        onChange={(v) => setExportDpi(Number(v))}
                        className="w-36"
                        align="right"
                        options={[
                          { value: "72", label: "72 DPI (Screen)" },
                          { value: "150", label: "150 DPI (Standard)" },
                          { value: "300", label: "300 DPI (Print)" },
                        ]}
                      />
                    </div>
                    {exportImageFormat !== "png" && (
                      <div className="flex items-center justify-between gap-3">
                        <label htmlFor="pdf-exp-q" className="text-[13px] font-medium text-[var(--text-secondary)]">
                          Quality ({exportQuality}%)
                        </label>
                        <input
                          id="pdf-exp-q"
                          type="range"
                          min={40}
                          max={100}
                          value={exportQuality}
                          onChange={(e) => setExportQuality(Number(e.target.value))}
                          className="w-36"
                        />
                      </div>
                    )}
                    <div>
                      <label htmlFor="pdf-exp-ranges" className="text-[13px] font-medium text-[var(--text-secondary)]">
                        Page range (blank = all)
                      </label>
                      <input
                        id="pdf-exp-ranges"
                        type="text"
                        value={pageRanges}
                        onChange={(e) => setPageRanges(e.target.value)}
                        placeholder="All pages"
                        className="mt-1 w-full rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3 py-2 text-[13px] text-[var(--text-primary)]"
                      />
                    </div>
                    {pdfiumBlocked && (
                      <p className="rounded-[10px] border border-amber-500/35 bg-amber-500/12 px-3 py-2 text-[12px] text-amber-900 dark:text-amber-200">
                        pdfium.dll was not found on this system. PDF → Images export requires pdfium.dll.
                      </p>
                    )}
                  </>
                )}

                {/* Output Folder */}
                <div>
                  <label htmlFor="pdf-out-dir" className="text-[13px] font-medium text-[var(--text-secondary)]">
                    Output folder
                  </label>
                  <div className="mt-1 flex items-center gap-1.5 rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2.5 py-1.5">
                    <button
                      type="button"
                      onClick={handlePickOutputFolder}
                      aria-label="Choose output folder"
                      className="cursor-pointer text-[var(--text-muted)] hover:text-[var(--text-primary)]"
                    >
                      <FolderOpen className="h-4 w-4 shrink-0" aria-hidden="true" />
                    </button>
                    <input
                      id="pdf-out-dir"
                      type="text"
                      value={outputDir}
                      onChange={(e) => setOutputDir(e.target.value)}
                      className="w-full bg-transparent text-[12px] text-[var(--text-primary)] focus:outline-none"
                    />
                  </div>
                </div>

                {mergeDisabled && (
                  <p className="rounded-[10px] border border-amber-500/35 bg-amber-500/12 px-3 py-2 text-[12px] text-amber-900 dark:text-amber-200">
                    Add at least one more PDF file to enable Merge.
                  </p>
                )}

                {validationError && (
                  <p
                    role="alert"
                    className="rounded-[10px] border border-rose-500/30 bg-rose-500/10 px-3 py-2 text-[12px] text-rose-700 dark:text-rose-200"
                  >
                    {validationError}
                  </p>
                )}
              </div>

              <button
                type="button"
                disabled={submitDisabled}
                onClick={handleSubmit}
                className="inline-flex h-11 w-full cursor-pointer items-center justify-center gap-2 rounded-[12px] bg-[var(--accent-primary)] px-4 text-[14px] font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-45"
              >
                <FileDown className="h-4 w-4" aria-hidden="true" />
                <span>{actionLabel}</span>
              </button>
            </aside>
          </div>
        </>
      )}
    </div>
  );
}
