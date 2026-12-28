import { useEffect, useRef, useState } from 'react';
import { Navbar } from './components/Navbar';
import { Hero } from './components/Hero';
import { ToolsDemo } from './components/ToolsDemo';
import { PrivacySection } from './components/PrivacySection';
import { SecuritySection } from './components/SecuritySection';
import { FaqSection } from './components/FaqSection';
import { Footer } from './components/Footer';
import { VerifyDownloadDialog } from './components/VerifyDownloadDialog';

export default function App() {
  const [verifyOpen, setVerifyOpen] = useState(false);
  const [activeToolIndex, setActiveToolIndex] = useState(0);
  const trigger = useRef<HTMLElement | null>(null);
  const openVerifier = () => {
    trigger.current = document.activeElement as HTMLElement;
    setVerifyOpen(true);
  };
  const progressRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const updateLine = () => {
      const el = progressRef.current;
      if (!el) return;
      const scrollable = Math.max(
        1,
        document.documentElement.scrollHeight - window.innerHeight
      );
      const ratio = Math.min(1, Math.max(0, window.scrollY / scrollable));
      el.style.transform = `scaleX(${ratio})`;
    };
    updateLine();
    window.addEventListener('scroll', updateLine, { passive: true });
    window.addEventListener('resize', updateLine);
    return () => {
      window.removeEventListener('scroll', updateLine);
      window.removeEventListener('resize', updateLine);
    };
  }, []);

  return (
    <>
      <div ref={progressRef} className="progressLine" aria-hidden="true" />
      <header id="top">
        <Navbar />
        <Hero onVerify={openVerifier} onSelectTool={setActiveToolIndex} />
      </header>
      <main>
        <ToolsDemo
          activeIndex={activeToolIndex}
          onSelectIndex={setActiveToolIndex}
        />
        <PrivacySection />
        <SecuritySection />
        <FaqSection />
      </main>
      <Footer onVerify={openVerifier} />
      <VerifyDownloadDialog
        returnFocusRef={trigger}
        open={verifyOpen}
        onClose={() => setVerifyOpen(false)}
      />
    </>
  );
}
