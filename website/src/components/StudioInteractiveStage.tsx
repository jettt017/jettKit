import {
  useEffect,
  useRef,
  useState,
  type CSSProperties,
} from 'react';
import { usePointerTilt } from '../hooks/useMotion';

interface ImageStudioDemoProps {
  quality: number;
}

function ImageStudioDemo({ quality }: ImageStudioDemoProps) {
  const [splitPos, setSplitPos] = useState(52);
  const [encodedUrl, setEncodedUrl] = useState<string>('');
  const [encodedKb, setEncodedKb] = useState<string>('Estimating…');

  useEffect(() => {
    let active = true;
    const img = new Image();
    img.onload = () => {
      try {
        const canvas = document.createElement('canvas');
        canvas.width = 512;
        canvas.height = 512;
        const ctx = canvas.getContext('2d');
        if (!ctx) return;
        ctx.drawImage(img, 0, 0, 512, 512);
        const dataUrl = canvas.toDataURL('image/webp', quality / 100);
        if (!active) return;
        setEncodedUrl(dataUrl);
        const base64 = dataUrl.split(',')[1] ?? '';
        const kb = (base64.length * 0.75) / 1024;
        setEncodedKb(`${kb.toFixed(1)} KB`);
      } catch {
        if (active) setEncodedKb('Preview ready');
      }
    };
    img.src = 'assets/illustrations/shield.webp';
    return () => {
      active = false;
    };
  }, [quality]);

  return (
    <div className="studio-widget studio-image-widget">
      <div className="compare-stage">
        <span className="compare-tag compare-tag-left">Original</span>
        <span className="compare-tag compare-tag-right">
          WebP {quality}% · {encodedKb}
        </span>
        <img
          src="assets/illustrations/shield.webp"
          alt="Original sample glass shield"
          className="compare-img"
        />
        <img
          src={encodedUrl || 'assets/illustrations/shield.webp'}
          alt={`WebP ${quality}% preview`}
          className="compare-img compare-img-after"
          style={{ clipPath: `inset(0 0 0 ${splitPos}%)` }}
        />
        <div
          className="compare-divider"
          style={{ left: `${splitPos}%` }}
          aria-hidden="true"
        >
          <span className="compare-handle">↔</span>
        </div>
        <input
          type="range"
          min={5}
          max={95}
          value={splitPos}
          aria-label="Compare original and WebP preview"
          className="compare-range"
          onChange={(e) => setSplitPos(Number(e.target.value))}
        />
      </div>
      <span className="studio-caption">
        Slide left or right to compare · Encoded locally in your browser
      </span>
    </div>
  );
}

interface VideoStudioDemoProps {
  targetMb: number;
}

function VideoStudioDemo({ targetMb }: VideoStudioDemoProps) {
  const tilt = usePointerTilt<HTMLDivElement>();

  return (
    <div className="studio-widget studio-video-widget">
      <div className="studio-video-frame" {...tilt}>
        <video
          src="assets/media/prism.mp4"
          poster="assets/webp/video.webp"
          controls
          muted
          playsInline
          preload="metadata"
          aria-label="Sample six-second prism video clip"
        />
      </div>
      <span className="studio-caption">
        6 s sample clip · Simulated target {targetMb} MB · Play or scrub on demand
      </span>
    </div>
  );
}

interface AudioStudioDemoProps {
  bitrateKbps: number;
}

function AudioStudioDemo({ bitrateKbps }: AudioStudioDemoProps) {
  const audioRef = useRef<HTMLAudioElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [playing, setPlaying] = useState(false);
  const [progress, setProgress] = useState(0);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const w = canvas.width;
    const h = canvas.height;
    ctx.clearRect(0, 0, w, h);

    const bars = 72;
    const gap = w / bars;
    for (let i = 0; i < bars; i++) {
      const env = Math.pow(Math.sin(i * 0.095 + 0.8), 2);
      const detail = 0.42 + 0.58 * Math.abs(Math.sin(i * 197));
      const barH = (22 + 122 * env) * detail;
      const ratio = i / bars;
      ctx.fillStyle = ratio <= progress ? '#18181b' : '#e59a54';
      const x = i * gap + 1.5;
      const y = (h - barH) / 2;
      ctx.beginPath();
      if (typeof ctx.roundRect === 'function') {
        ctx.roundRect(x, y, Math.max(3, gap - 3.5), barH, 3);
      } else {
        ctx.rect(x, y, Math.max(3, gap - 3.5), barH);
      }
      ctx.fill();
    }
  }, [progress]);

  useEffect(() => {
    const audio = audioRef.current;
    return () => {
      if (audio) {
        audio.pause();
        audio.currentTime = 0;
      }
    };
  }, []);

  const togglePlay = () => {
    const audio = audioRef.current;
    if (!audio) return;
    if (playing) {
      audio.pause();
    } else {
      void audio.play().catch(() => {
        setPlaying(false);
      });
    }
  };

  return (
    <div className="studio-widget studio-audio-widget">
      <div className="audio-wave-card">
        <canvas
          ref={canvasRef}
          width={640}
          height={180}
          className="audio-wave-canvas"
          aria-label="Audio sample waveform"
        />
        <audio
          ref={audioRef}
          src="assets/media/surf.mp3"
          preload="none"
          onPlay={() => setPlaying(true)}
          onPause={() => setPlaying(false)}
          onEnded={() => {
            setPlaying(false);
            setProgress(0);
          }}
          onTimeUpdate={(e) => {
            const el = e.currentTarget;
            if (el.duration > 0) {
              setProgress(el.currentTime / el.duration);
            }
          }}
        />
        <div className="audio-controls-row">
          <button
            type="button"
            className="pill studio-action-btn"
            onClick={togglePlay}
          >
            {playing ? 'Pause sample' : 'Play soft surf · 0:08'}
          </button>
          <span className="audio-meta-pill">{bitrateKbps} kbps MP3</span>
        </div>
      </div>
      <span className="studio-caption">
        User-triggered audio sample · Illustrative waveform meter
      </span>
    </div>
  );
}

interface PdfStudioDemoProps {
  dpi: number;
}

function PdfStudioDemo({ dpi }: PdfStudioDemoProps) {
  const [pages, setPages] = useState<number[]>([1, 2, 3]);
  const dragIndexRef = useRef<number | null>(null);

  const swapPages = (i: number, j: number) => {
    if (i === j) return;
    setPages((prev) => {
      const next = [...prev];
      [next[i], next[j]] = [next[j], next[i]];
      return next;
    });
  };

  return (
    <div className="studio-widget studio-pdf-widget">
      <div className="pdf-pages-grid" role="list" aria-label="Reorderable sample PDF pages">
        {pages.map((pageNum, idx) => (
          <button
            key={pageNum}
            type="button"
            role="listitem"
            className="pdf-page-card"
            draggable
            aria-label={`Page ${pageNum}, position ${idx + 1} of 3. Click to swap with next page.`}
            onDragStart={() => {
              dragIndexRef.current = idx;
            }}
            onDragOver={(e) => e.preventDefault()}
            onDrop={() => {
              if (dragIndexRef.current !== null) {
                swapPages(dragIndexRef.current, idx);
                dragIndexRef.current = null;
              }
            }}
            onDragEnd={() => {
              dragIndexRef.current = null;
            }}
            onClick={() => swapPages(idx, (idx + 1) % pages.length)}
          >
            <img
              src="assets/webp/pdf.webp"
              alt=""
              draggable={false}
              style={
                {
                  filter: `hue-rotate(${(pageNum - 1) * 42}deg)`,
                } as CSSProperties
              }
            />
            <span>Page {pageNum}</span>
          </button>
        ))}
      </div>
      <span className="studio-caption" aria-live="polite">
        Order: {pages.map((p) => `P${p}`).join(' → ')} · Export {dpi} DPI · Drag or click a page to reorder
      </span>
    </div>
  );
}

interface DownloaderStudioDemoProps {
  resolution: number;
}

function DownloaderStudioDemo({ resolution }: DownloaderStudioDemoProps) {
  const [percent, setPercent] = useState(0);
  const tilt = usePointerTilt<HTMLImageElement>();

  useEffect(() => {
    if (percent > 0 && percent < 100) {
      const timer = window.setTimeout(() => {
        setPercent((prev) => Math.min(100, prev + 4));
      }, 55);
      return () => window.clearTimeout(timer);
    }
  }, [percent]);

  const running = percent > 0 && percent < 100;

  return (
    <div className="studio-widget studio-download-widget">
      <img
        src="assets/webp/download.webp"
        alt=""
        className="download-demo-art"
        {...tilt}
      />
      <div className="download-progress-track" aria-hidden="true">
        <div
          className="download-progress-fill"
          style={{ width: `${percent}%` }}
        />
      </div>
      <button
        type="button"
        className="pill studio-action-btn"
        disabled={running}
        onClick={() => setPercent(4)}
      >
        {percent === 100
          ? `Replay ${resolution}p demo`
          : running
            ? `Downloading ${resolution}p · ${percent}%`
            : `Simulate ${resolution}p MP4`}
      </button>
      <span className="studio-caption" aria-live="polite">
        Browser simulation · Uses no network and saves no files
      </span>
    </div>
  );
}

export interface StudioInteractiveStageProps {
  toolId: string;
  displayNumber: number;
}

export function StudioInteractiveStage({
  toolId,
  displayNumber,
}: StudioInteractiveStageProps) {
  switch (toolId) {
    case 'image':
      return <ImageStudioDemo quality={displayNumber} />;
    case 'video':
      return <VideoStudioDemo targetMb={displayNumber} />;
    case 'audio':
      return <AudioStudioDemo bitrateKbps={displayNumber} />;
    case 'pdf':
      return <PdfStudioDemo dpi={displayNumber} />;
    case 'downloader':
      return <DownloaderStudioDemo resolution={displayNumber} />;
    default:
      return null;
  }
}
