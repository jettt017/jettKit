import { useState } from 'react';
import { Navbar } from './components/Navbar';
import { Hero } from './components/Hero';
import { ToolsDemo } from './components/ToolsDemo';
import { PrivacySection } from './components/PrivacySection';
import { FaqSection } from './components/FaqSection';
import { Footer } from './components/Footer';
import { ReleaseDialog } from './components/ReleaseDialog';

export default function App() {
  const [releaseOpen, setReleaseOpen] = useState(false);

  return (
    <>
      <header id="top">
        <Navbar onOpenRelease={() => setReleaseOpen(true)} />
        <Hero onOpenRelease={() => setReleaseOpen(true)} />
      </header>
      <main>
        <ToolsDemo />
        <PrivacySection />
        <FaqSection />
      </main>
      <Footer onOpenRelease={() => setReleaseOpen(true)} />
      <ReleaseDialog
        open={releaseOpen}
        onClose={() => setReleaseOpen(false)}
      />
    </>
  );
}
