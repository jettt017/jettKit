import { RELEASE_METADATA } from '../data/release';

export function Navbar() {
  return (
    <nav>
      <a href="#top" className="brand">
        <img width={30} src="assets/brand/jettkit.svg" alt="" />
        JettKit
      </a>
      <div className="links">
        <a href="#tools">Tools</a>
        <a href="#privacy">Privacy</a>
        <a href="#faq">FAQ</a>
      </div>
      <a
        href={RELEASE_METADATA.downloadUrl}
        download={RELEASE_METADATA.installerFileName}
        className="pill"
      >
        <img width={16} src="assets/icons/windows.svg" alt="" />
        Download for Windows
      </a>
    </nav>
  );
}
